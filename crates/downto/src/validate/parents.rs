//! The rule of LRM 1076-2008 11.3 for the subprograms that a process with
//! `all` is a parent of: one that another design unit declares reads no
//! signal but its formal parameters and those of its parents.
//!
//! A process is a parent of each subprogram that it calls, and of those that
//! these call in turn (4.3). An instance of a package or subprogram is a
//! declaration of its own, with the declarations of its uninstantiated one
//! (4.4, 4.9). So the unit that declares a subprogram of an instance is the
//! one with the instance, and the walk of the calls keeps where the instances
//! around each body are declared.
//!
//! What the called subprograms lead to is found once for the project, with
//! the subprograms that call each other taken together, so a process looks
//! only at its own calls where they lead to no such subprogram.
use super::calls::{self, Call, Within, body_calls};
use crate::base::{FastMap, FastSet, Severity, strict};
use crate::db::{Db, Origin, Project, SourceFile};
use crate::eval::{self, Issue, Loc};
use crate::hir::{self, BodyId, DeclKind, Expr, ExprId, Sensitivity, SubprogramForm};
use crate::index::{FileAstId, UnitKind, UnitSource, file_units};
use crate::resolve::{self, Arena, Container, DeclKey};
use crate::ty::{self, AliasTy, DeclTy, Overload, Uninstantiated};
use std::sync::Arc;

/// The unit that declares something. None where it is not known, as for a
/// declaration seen through an interface package.
type Home = Option<UnitSource>;

/// A subprogram that reads a signal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Reader {
    body: BodyId,
    key: DeclKey,
    home: UnitSource,
    /// Where its body reads a signal.
    at: ExprId,
}

/// Subprograms that call each other, or one alone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Group {
    readers: Vec<Reader>,
    /// The groups with readers that these call, in the order of the calls. One
    /// without readers that leads to a single group is passed over.
    next: Vec<usize>,
    /// The first reader of each unit that the group has or leads to, for
    /// [`UNITS`] units at most.
    units: Vec<Reader>,
}

/// One more than the units that a process can have readers of without an
/// error: its own and the entity of that.
const UNITS: usize = 3;

/// What a call names, and where it is in a package instance.
type Entry = (DeclKey, Option<Within>);

/// What the calls of the processes with `all` lead to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Readers {
    /// Each after those it leads to.
    groups: Vec<Group>,
    /// The group of each call that leads to a reader.
    entries: FastMap<Entry, usize>,
}

/// The calls of the processes with `all` of the unit `ast` of `file`.
#[salsa::tracked(returns(clone))]
pub fn all_calls_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<[Call]> {
    db.note_execution("calls of all");
    let mut out = Vec::new();
    let mut seen: FastSet<Entry> = FastSet::default();
    for arena in super::arenas(db, UnitSource { file, ast }) {
        for c in calls_of_all(db, project, arena) {
            if seen.insert((c.key.clone(), c.within.clone())) {
                out.push(c.clone());
            }
        }
    }
    out.into()
}

/// The calls of the process `arena` if it has the sensitivity list `all`.
fn calls_of_all(db: &dyn Db, project: Project, arena: Arena) -> &[Call] {
    match arena {
        Arena::Body(id @ BodyId::Process(..))
            if matches!(hir::body(db, id).sensitivity, Some(Sensitivity::All)) =>
        {
            &body_calls(db, project, id).calls
        }
        _ => &[],
    }
}

/// The subprograms that read a signal and that a process with `all` is a
/// parent of.
#[salsa::tracked(returns(ref))]
pub fn readers_query(db: &dyn Db, project: Project) -> Readers {
    db.note_execution("signal_readers");
    let calls = calls_of_processes(db, project);
    let calls: Vec<&Call> = calls.iter().flat_map(|c| c.iter()).collect();
    let reads = |b| body_calls(db, project, b).reads.is_some();
    let leading = leading(db, project, &calls, reads);
    if leading.is_empty() {
        return Readers::default();
    }
    Walk {
        db,
        project,
        leading,
        ids: FastMap::default(),
        nodes: Vec::new(),
    }
    .readers(&calls)
}

/// The calls of the processes with `all` of each unit that is not of a library
/// that comes with the tool.
pub(crate) fn calls_of_processes(db: &dyn Db, project: Project) -> Vec<Arc<[Call]>> {
    let mut calls: Vec<Arc<[Call]>> = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for s in file_units(db, file).units() {
            if resolve::unit_id(db, UnitSource { file, ast: s.ast }).is_some() {
                calls.push(all_calls_query(db, project, file, s.ast));
            }
        }
    }
    calls
}

/// The bodies that are `wanted` or call one of these, of those that `calls`
/// lead to.
pub(crate) fn leading(
    db: &dyn Db,
    project: Project,
    calls: &[&Call],
    wanted: impl Fn(BodyId) -> bool,
) -> FastSet<BodyId> {
    let mut callers: FastMap<BodyId, Vec<BodyId>> = FastMap::default();
    let mut found = Vec::new();
    let mut seen: FastSet<BodyId> = FastSet::default();
    let mut todo: Vec<BodyId> = calls.iter().map(|c| c.body).collect();
    while let Some(b) = todo.pop() {
        if !seen.insert(b) {
            continue;
        }
        let own = body_calls(db, project, b);
        db.note_steps("signal readers", 1 + own.calls.len());
        if wanted(b) {
            found.push(b);
        }
        for c in &own.calls {
            callers.entry(c.body).or_default().push(b);
            todo.push(c.body);
        }
    }
    let mut out: FastSet<BodyId> = FastSet::default();
    while let Some(b) = found.pop() {
        if out.insert(b) {
            found.extend(callers.remove(&b).into_iter().flatten());
        }
    }
    out
}

/// The subprograms that break the rule for the process `arena` with `all`, one
/// issue each, at the call that leads to it first. A function of the entity of
/// an architecture is a deviation, reported once for a process.
pub(super) fn issues(db: &dyn Db, project: Project, arena: Arena) -> Vec<Issue> {
    let calls = calls_of_all(db, project, arena);
    if calls.is_empty() {
        return Vec::new();
    }
    let all = readers_query(db, project);
    if all.entries.is_empty() {
        return Vec::new();
    }
    let own = arena.unit();
    let entity = |u: UnitSource| is_entity_of(db, u, own);
    let foreign = |r: &Reader| r.home != own && !entity(r.home);
    let mut out = Vec::new();
    let mut of_entity = None;
    let mut met: FastSet<usize> = FastSet::default();
    let mut seen: FastSet<(BodyId, UnitSource)> = FastSet::default();
    for c in calls {
        let Some(&first) = all.entries.get(&(c.key.clone(), c.within.clone())) else {
            continue;
        };
        let mut todo = vec![first];
        while let Some(g) = todo.pop() {
            let group = &all.groups[g];
            db.note_steps("signal readers", 1);
            if of_entity.is_none() {
                // One that is left out of the units of its group is met below,
                // as some other unit of the group is foreign.
                let mut readers = group.readers.iter().chain(&group.units);
                of_entity = readers.find(|r| entity(r.home)).map(|r| (c, r));
            }
            if !group.units.iter().any(foreign) || !met.insert(g) {
                continue;
            }
            for r in group.readers.iter().filter(|r| foreign(r)) {
                if seen.insert((r.body, r.home)) {
                    out.push(issue(db, c, r, eval::ops::code::PARENT_READS));
                }
            }
            todo.extend(group.next.iter().rev());
        }
    }
    out.extend(of_entity.map(|(c, r)| issue(db, c, r, strict::ENTITY_READER)));
    out
}

/// Whether `entity` is the entity declaration of the architecture `own`.
fn is_entity_of(db: &dyn Db, entity: UnitSource, own: UnitSource) -> bool {
    match (resolve::unit_id(db, entity), resolve::unit_id(db, own)) {
        (Some(e), Some(a)) => {
            (e.kind, a.kind) == (UnitKind::Entity, UnitKind::Architecture)
                && (e.library, e.primary) == (a.library, a.primary)
        }
        _ => false,
    }
}

fn issue(db: &dyn Db, call: &Call, r: &Reader, code: &'static str) -> Issue {
    let direct = r.key == call.key && call.within.is_none();
    let word = |k: &DeclKey| match calls::kind_of(db, k) {
        Some(DeclKind::Subprogram { function: true, .. }) => "function",
        Some(DeclKind::Subprogram { .. }) => "procedure",
        _ => "subprogram",
    };
    let through = if direct {
        String::new()
    } else if let Some(Within { instance, .. }) = &call.within {
        format!(" through package {}", instance.name)
    } else {
        format!(" through {} {}", word(&call.key), call.key.name)
    };
    Issue {
        code,
        severity: Severity::Error,
        expr: call.at,
        message: format!(
            "{} {} of {} reads the signal {}, so a process of another design unit with the sensitivity list all cannot call it{through} (LRM 11.3)",
            word(&r.key),
            r.key.name,
            unit_name(db, r.home),
            signal_name(db, r),
        ),
        related: Some((Arena::Body(r.body), Loc::Expr(r.at))),
    }
}

/// The name of the signal that the body of `r` reads.
fn signal_name(db: &dyn Db, r: &Reader) -> String {
    let name = match hir::body(db, r.body).expr(r.at) {
        Expr::Name(n) => Some(n.to_string()),
        Expr::Selected { suffix, .. } => suffix.as_ref().map(ToString::to_string),
        Expr::External { path, .. } => {
            let last = path.segments.last().and_then(|s| s.name.as_ref());
            last.map(ToString::to_string)
        }
        _ => None,
    };
    name.unwrap_or_default()
}

fn unit_name(db: &dyn Db, u: UnitSource) -> String {
    let Some(id) = resolve::unit_id(db, u) else {
        return "a unit".to_owned();
    };
    let (library, name) = (&id.library, &id.primary);
    match (id.kind, &id.secondary) {
        (UnitKind::Architecture, Some(a)) => format!("architecture {library}.{name}({a})"),
        (UnitKind::Entity, _) => format!("entity {library}.{name}"),
        (UnitKind::PackageInstance, _) => format!("package instance {library}.{name}"),
        (UnitKind::PackageBody, _) => format!("package body {library}.{name}"),
        _ => format!("package {library}.{name}"),
    }
}

/// An uninstantiated package or subprogram around a body, and where the
/// instance of it that is called is declared.
#[derive(Clone)]
struct Around {
    scope: Scope,
    home: Home,
}

#[derive(Clone)]
enum Scope {
    Package(Arc<ty::Shape>),
    Subprogram(BodyId),
}

/// A body that is called, the unit that declares its subprogram, and those of
/// the instances around it.
type State = (BodyId, DeclKey, Home, Vec<Home>);

/// A called subprogram that leads to a reader.
struct Node {
    reader: Option<Reader>,
    /// What its body calls that leads to one, in the order of the calls.
    calls: Vec<usize>,
}

struct Walk<'a> {
    db: &'a dyn Db,
    project: Project,
    /// The bodies that lead to a reader.
    leading: FastSet<BodyId>,
    ids: FastMap<State, usize>,
    nodes: Vec<Node>,
}

impl Walk<'_> {
    /// What `calls` lead to.
    fn readers(mut self, calls: &[&Call]) -> Readers {
        let none: Arc<[Around]> = Arc::from([]);
        let mut todo = Vec::new();
        let mut entries: FastMap<Entry, usize> = FastMap::default();
        for c in calls {
            if self.leading.contains(&c.body) {
                let node = self.node(c, &none, &mut todo);
                entries.insert((c.key.clone(), c.within.clone()), node);
            }
        }
        while let Some((node, body, around)) = todo.pop() {
            let own = body_calls(self.db, self.project, body);
            self.db.note_steps("signal readers", 1 + own.calls.len());
            for c in &own.calls {
                if self.leading.contains(&c.body) {
                    let to = self.node(c, &around, &mut todo);
                    self.nodes[node].calls.push(to);
                }
            }
        }
        let (groups, group_of) = groups(self.nodes);
        // A body can lead to one that is of no known unit alone.
        let entries = entries.into_iter();
        let entries = entries.filter_map(|(e, n)| Some((e, group_of[n]?)));
        Readers {
            groups,
            entries: entries.collect(),
        }
    }

    /// The node of what `call` calls in the scopes `around`, which is added to
    /// `todo` where it is new.
    fn node(
        &mut self,
        call: &Call,
        around: &[Around],
        todo: &mut Vec<(usize, BodyId, Arc<[Around]>)>,
    ) -> usize {
        let (key, home, around) = self.enter(call, around);
        let homes = around.iter().map(|a| a.home).collect();
        let state = (call.body, key, home, homes);
        if let Some(&n) = self.ids.get(&state) {
            return n;
        }
        let n = self.nodes.len();
        let reads = body_calls(self.db, self.project, call.body).reads;
        let reader = reads.zip(home).map(|(at, home)| Reader {
            body: call.body,
            key: state.1.clone(),
            home,
            at,
        });
        self.nodes.push(Node {
            reader,
            calls: Vec::new(),
        });
        self.ids.insert(state, n);
        todo.push((n, call.body, around.into()));
        n
    }

    /// The subprogram that `call` calls, the unit that declares it, and the
    /// scopes around its body, where the call is in the scopes `around`.
    fn enter(&self, call: &Call, around: &[Around]) -> (DeclKey, Home, Vec<Around>) {
        let (db, project) = (self.db, self.project);
        let mut outer = around.to_vec();
        if let Some(Within { instance, packages }) = &call.within {
            let home = self.home(instance, around, &mut Vec::new(), 0);
            for p in packages.iter() {
                self.push_package(p, home, &mut outer);
            }
        }
        let mut key = call.key.clone();
        if matches!(calls::kind_of(db, &key), Some(DeclKind::Alias { .. }))
            && let DeclTy::Alias(AliasTy::Subprogram {
                target: Overload::Decl(k),
                ..
            }) = ty::decl_type(db, project, &key)
        {
            key = k;
        }
        let mut inner = Vec::new();
        let mut home = self.home(&key, &outer, &mut inner, 0);
        match calls::kind_of(db, &key) {
            Some(DeclKind::Subprogram {
                form: SubprogramForm::Instance,
                ..
            }) => {
                outer.extend(inner.iter().cloned());
                let types = ty::instance_types(db, project, Container::Decl(key.clone()));
                if let Some(Uninstantiated::Subprogram(g)) = &types.of {
                    self.home(g, &outer, &mut inner, 0);
                }
                let scope = Scope::Subprogram(call.body);
                inner.push(Around { scope, home });
            }
            Some(DeclKind::Subprogram { generic: true, .. }) => {
                // In its own body the name of a generic subprogram is that of
                // the instance (4.4).
                let itself =
                    |a: &&Around| matches!(a.scope, Scope::Subprogram(b) if b == call.body);
                if let Some(a) = outer.iter().rev().find(itself) {
                    home = a.home;
                    inner.push(a.clone());
                }
            }
            _ => {}
        }
        // The names in an uninstantiated declaration are those of no unit.
        if home == Some(key.arena.unit())
            && key.instance.is_none()
            && inner.is_empty()
            && calls::is_generic(db, project, call.body)
        {
            home = None;
        }
        (key, home, inner)
    }

    fn push_package(&self, of: &Container, home: Home, to: &mut Vec<Around>) {
        let shape = ty::shape(
            self.db,
            self.project,
            of,
            &Uninstantiated::Package(of.clone()),
        );
        if let Some(shape) = shape {
            to.push(Around {
                scope: Scope::Package(Arc::new(shape)),
                home,
            });
        }
    }

    /// The unit that declares `k`, a name in the scopes `around`. Those that
    /// are around the declaration of `k` are added to `inner`, the innermost
    /// last.
    fn home(&self, k: &DeclKey, around: &[Around], inner: &mut Vec<Around>, depth: u32) -> Home {
        // An instance of itself is an error.
        if depth > 256 {
            return None;
        }
        let Some(i) = &k.instance else {
            return self.declared(k, around, inner);
        };
        let home = match &i.container {
            Container::Unit(u) => Some(*u),
            Container::Decl(c) => match calls::kind_of(self.db, c) {
                Some(DeclKind::InterfacePackage { .. }) => None,
                _ => self.home(c, around, &mut Vec::new(), depth + 1),
            },
        };
        let types = ty::instance_types(self.db, self.project, i.container.clone());
        if let Some(Uninstantiated::Package(p)) = &types.of {
            if let Container::Decl(p) = p {
                self.home(p, around, inner, depth + 1);
            }
            self.push_package(p, home, inner);
        }
        home
    }

    /// [`Self::home`] for a declaration that is seen through no instance.
    fn declared(&self, k: &DeclKey, around: &[Around], inner: &mut Vec<Around>) -> Home {
        let mut found: Vec<Around> = Vec::new();
        let (mut arena, mut region) = (k.arena, k.region.clone());
        while !around.is_empty() {
            let mut here: Vec<(usize, &Around)> = Vec::new();
            for a in around {
                match &a.scope {
                    Scope::Package(s) if s.holds(arena, &region) => {
                        here.push((s.prefix.len() + 1, a));
                    }
                    Scope::Subprogram(b) if arena == Arena::Body(*b) => here.push((0, a)),
                    _ => {}
                }
            }
            // The last of two for one scope is that of the innermost instance.
            here.sort_by_key(|(n, _)| *n);
            here.reverse();
            here.dedup_by_key(|(n, _)| *n);
            found.extend(here.into_iter().map(|(_, a)| a.clone()));
            let Arena::Body(b) = arena else { break };
            let scope = hir::body_scope(self.db, b);
            arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
            let (file, ast, key) = crate::infer::split(arena);
            let table = resolve::table_query(self.db, file, ast, key);
            let Some(parent) = scope.decl.and_then(|d| table.key(d)) else {
                break;
            };
            region = parent.region.clone();
        }
        let home = found.first().map_or(Some(k.arena.unit()), |a| a.home);
        inner.extend(found.into_iter().rev());
        home
    }
}

/// The groups of nodes that call each other, each after those it leads to, and
/// the group of each node: None where it leads to no reader.
fn groups(nodes: Vec<Node>) -> (Vec<Group>, Vec<Option<usize>>) {
    let mut out: Vec<Group> = Vec::new();
    let mut group_of: Vec<Option<usize>> = vec![None; nodes.len()];
    let calls: Vec<Vec<usize>> = nodes.iter().map(|n| n.calls.clone()).collect();
    for mut members in resolve::components(&calls) {
        members.sort_unstable();
        let mut next: Vec<usize> = Vec::new();
        let mut met: FastSet<usize> = FastSet::default();
        for &m in &members {
            let to = nodes[m].calls.iter().filter_map(|&c| group_of[c]);
            next.extend(to.filter(|g| met.insert(*g)));
        }
        let own = members.iter().filter_map(|&m| nodes[m].reader.clone());
        let readers: Vec<Reader> = own.collect();
        let group = match (readers.is_empty(), next.as_slice()) {
            (true, []) => continue,
            (true, [one]) => *one,
            _ => {
                let mut units: Vec<Reader> = Vec::new();
                let below = next.iter().flat_map(|&g| &out[g].units);
                for r in readers.iter().chain(below) {
                    if units.len() < UNITS && units.iter().all(|u| u.home != r.home) {
                        units.push(r.clone());
                    }
                }
                out.push(Group {
                    readers,
                    next,
                    units,
                });
                out.len() - 1
            }
        };
        for m in members {
            group_of[m] = Some(group);
        }
    }
    (out, group_of)
}
