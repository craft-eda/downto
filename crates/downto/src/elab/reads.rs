//! The signals that the subprograms a process is a parent of read, for the
//! sensitivity set of `all` (LRM 1076-2008 4.3, 11.3).
//!
//! A process is a parent of each subprogram that it calls, and of those that
//! these call in turn. The rule of 11.3 is applied to the statements of each,
//! without the formal signal parameters of the subprogram and its parents.
//! What a body calls is [`crate::validate::body_calls`]. One query per
//! subprogram body keeps what the body adds itself; the set of a process
//! follows the calls from there, each body once.
//!
//! The instances of a generic package share its bodies. What differs between
//! them, a signal of the package or an index with a generic, is known where
//! the call tells the instance ([`site`]), and so is the actual of a formal
//! generic subprogram (4.9, 6.5.6.2).
use super::process::{Analyser, Lsp, in_order};
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{BodyId, BodyKey, DeclKind, ExprId, SubprogramForm};
use crate::index::FileAstId;
use crate::resolve::{Arena, Container, DeclKey, Instance};
use crate::ty::{Overload, Uninstantiated};
use crate::validate::{BodyCalls, Callee, in_generic_subprogram, is_generic};
use std::sync::Arc;

/// A name in a sensitivity set, and the signal it names as a whole, if it is
/// the name of one: one entry of the set does for all such names.
pub(super) type Read = (Lsp, Option<DeclKey>);

/// What a process or the body of a subprogram reads and calls itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Reads {
    /// The signals its statements add to the set, in the order of the text,
    /// each with whether it is the same in all instances.
    pub names: Vec<(Read, bool)>,
    /// What it calls that can read a signal, in the order of the calls.
    pub calls: Vec<Called>,
    /// The first place where what it adds is not known.
    pub unknown: Option<Lsp>,
    /// Whether the package instance the body is of can tell what is static in
    /// it, and so what is not known here.
    pub by_instance: bool,
}

/// What a body calls.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Called {
    /// A body, by the name of a subprogram that it is of; without one where
    /// the call is in a package instance that the body declares.
    Body(BodyId, Option<DeclKey>),
    /// The actual of a formal generic subprogram, at a place.
    Formal(DeclKey, Lsp),
}

/// A body in the package instance it is of, where that is known.
type Node = (BodyId, Option<Arc<Instance>>);

/// What a call adds, through any number of calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Reached {
    pub names: Vec<Read>,
    pub unknown: Option<Lsp>,
}

/// How many calls a process can have for what each adds to be found for each
/// and kept, so that processes that call the same subprogram share it. The
/// calls of a process with more are followed together, since those of one can
/// be most of those of the next.
const KEPT: usize = 8;

/// The signals that the subprograms add that a process calls, and those they
/// call, depth first in the order of the calls, and the first place where
/// these are not known.
pub(super) fn called(
    db: &dyn Db,
    project: Project,
    calls: &BodyCalls,
    arena: Arena,
    names: &mut Vec<Read>,
) -> Option<Lsp> {
    let mut unknown = None;
    let calls = nodes(db, project, &listed(calls, arena), None, &mut unknown);
    if calls.len() > KEPT {
        let all = follow(db, project, calls);
        names.extend(all.names);
        return unknown.or(all.unknown);
    }
    for (b, site) in calls {
        if let (file, ast, Some(key)) = crate::infer::split(Arena::Body(b)) {
            let one = reached_query(db, project, file, ast, key, site);
            names.extend(one.names.iter().cloned());
            unknown = unknown.or_else(|| one.unknown.clone());
        }
    }
    unknown
}

/// What a call of the subprogram body `key` adds, in the instance `site`.
#[salsa::tracked(returns(ref))]
pub fn reached_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
    site: Option<Arc<Instance>>,
) -> Reached {
    match crate::infer::join(file, unit_ast, Some(key)) {
        Arena::Body(id) => follow(db, project, vec![(id, site)]),
        Arena::Unit(_) => Reached::default(),
    }
}

/// What the calls of the bodies `calls` add, each body once in each instance.
fn follow(db: &dyn Db, project: Project, calls: Vec<Node>) -> Reached {
    let mut out = Reached::default();
    let mut seen: FastSet<Node> = FastSet::default();
    let mut todo = calls;
    todo.reverse();
    while let Some(node) = todo.pop() {
        if seen.contains(&node) {
            continue;
        }
        let (b, site) = &node;
        let (file, ast, Some(key)) = crate::infer::split(Arena::Body(*b)) else {
            continue;
        };
        let mut reads = reads_query(db, project, file, ast, key, None);
        if reads.by_instance && site.is_some() {
            reads = reads_query(db, project, file, ast, key, site.clone());
        }
        db.note_steps("sensitivity of calls", 1 + reads.calls.len());
        for ((name, object), same) in &reads.names {
            match (same, site) {
                (true, _) => out.names.push((name.clone(), object.clone())),
                (false, Some(i)) => {
                    let name = Lsp {
                        site: Some(i.clone()),
                        ..name.clone()
                    };
                    // A whole name that differs is of a signal of the package.
                    let object = object.as_ref().map(|k| DeclKey {
                        instance: Some(i.clone()),
                        ..k.clone()
                    });
                    out.names.push((name, object));
                }
                (false, None) => {
                    out.unknown.get_or_insert_with(|| name.clone());
                }
            }
        }
        out.unknown = out.unknown.or_else(|| reads.unknown.clone());
        let next = nodes(db, project, &reads.calls, site.as_ref(), &mut out.unknown);
        seen.insert(node);
        todo.extend(next.into_iter().rev().filter(|c| !seen.contains(c)));
    }
    out.names = once(out.names);
    out
}

/// The bodies that the calls `calls` of a body in the instance `site` execute,
/// each where it is first. One that is not known goes to `unknown`.
fn nodes(
    db: &dyn Db,
    project: Project,
    calls: &[Called],
    site: Option<&Arc<Instance>>,
    unknown: &mut Option<Lsp>,
) -> Vec<Node> {
    let mut seen: FastSet<Node> = FastSet::default();
    let mut out = Vec::with_capacity(calls.len());
    for c in calls {
        let node = match c {
            Called::Body(b, k) => {
                let of = k
                    .as_ref()
                    .and_then(|k| self::site(db, project, k, *b, site));
                (*b, of)
            }
            Called::Formal(k, at) => match actual(db, project, k, site) {
                Callee::None => continue,
                Callee::Body(b, k) => (b, self::site(db, project, &k, b, None)),
                Callee::Formal(_) | Callee::Unknown => {
                    unknown.get_or_insert_with(|| at.clone());
                    continue;
                }
            },
        };
        if seen.insert(node.clone()) {
            out.push(node);
        }
    }
    out
}

/// The package instance that a call of the subprogram `k` with the body `b` is
/// of, in a body of the instance `around`: the one it is seen through, or that
/// around it for another subprogram of the package (LRM 4.9). None where the
/// body is of no instance, and where what it reads is not followed: through an
/// alias, in a generic subprogram, and for a package or an instance that a
/// generic package or a subprogram declares.
fn site(
    db: &dyn Db,
    project: Project,
    k: &DeclKey,
    b: BodyId,
    around: Option<&Arc<Instance>>,
) -> Option<Arc<Instance>> {
    let instance = k.instance.as_ref().or(around)?;
    let own = |k: &DeclKey| crate::eval::by_uninstantiated(db, project, k, &|_| false);
    let declared = |c: &Container| match c {
        Container::Unit(_) => true,
        Container::Decl(k) => k.instance.is_none() && matches!(k.arena, Arena::Unit(_)) && !own(k),
    };
    let subprogram = matches!(
        crate::ty::decl_kind(db, &k.uninstantiated()),
        Some(DeclKind::Subprogram {
            form: SubprogramForm::Declaration | SubprogramForm::Body,
            ..
        })
    );
    if !subprogram || !own(&k.uninstantiated()) || in_generic_subprogram(db, b) {
        return None;
    }
    let types = crate::ty::instance_types(db, project, instance.container.clone());
    let of = match &types.of {
        Some(Uninstantiated::Package(p)) => declared(p),
        _ => false,
    };
    (of && declared(&instance.container)).then(|| instance.clone())
}

/// What a call of the formal generic subprogram `k` executes in the package
/// instance `site`.
fn actual(db: &dyn Db, project: Project, k: &DeclKey, site: Option<&Arc<Instance>>) -> Callee {
    let Some(site) = site.filter(|_| k.instance.is_none()) else {
        return Callee::Unknown;
    };
    let formal = Overload::Decl(DeclKey {
        instance: Some(site.clone()),
        ..k.clone()
    });
    let none = FastMap::default();
    match super::denoted(db, project, &formal, None, &none, &|_, _| {}) {
        Some(super::SubActual::Declared(k)) => crate::validate::callee(db, project, &k),
        Some(super::SubActual::Predefined { .. }) => Callee::None,
        None => Callee::Unknown,
    }
}

/// Each name once, where it is first.
pub(super) fn once(names: Vec<Read>) -> Vec<Read> {
    let (mut objects, mut parts) = (FastSet::default(), FastSet::default());
    let mut names = names;
    names.retain(|(l, object)| match object {
        Some(k) => objects.insert(k.clone()),
        None => parts.insert(l.clone()),
    });
    names
}

/// What the body `arena` calls, in the order of the calls.
fn listed(calls: &BodyCalls, arena: Arena) -> Vec<Called> {
    let mut formals = calls.formals.iter().peekable();
    let mut out = Vec::with_capacity(calls.calls.len() + calls.formals.len());
    for i in 0..=calls.calls.len() {
        while let Some((_, k, at)) = formals.next_if(|f| f.0 == i) {
            out.push(Called::Formal(k.clone(), Lsp::at(arena, *at)));
        }
        out.extend(calls.calls.get(i).map(|c| {
            let key = c.within.is_none().then(|| c.key.clone());
            Called::Body(c.body, key)
        }));
    }
    out
}

/// What the subprogram body `key` reads and calls itself, in the package
/// instance `site` where that decides it.
#[salsa::tracked(returns(ref))]
pub fn reads_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
    site: Option<Arc<Instance>>,
) -> Reads {
    db.note_execution("subprogram_reads");
    let arena = crate::infer::join(file, unit_ast, Some(key));
    let Arena::Body(id) = arena else {
        return Reads::default();
    };
    let mut an = Analyser::of_instance(db, project, arena, site.clone());
    an.skip_parameters = true;
    let mut names = Vec::new();
    for st in an.body.clone().stmts.iter() {
        an.all_rule(&st.kind, &mut names);
    }
    db.note_steps("process shape", an.body.stmts.len());
    let calls = crate::validate::body_calls(db, project, id);
    let mut out = Reads {
        names: Vec::new(),
        calls: listed(calls, arena),
        unknown: calls.unknown.map(|(arena, expr)| Lsp::at(arena, expr)),
        by_instance: false,
    };
    let mut undecided = an.unknown.is_some();
    out.unknown = out.unknown.or(an.unknown.take());
    in_order(&mut names);
    let generic = !names.is_empty() && is_generic(db, project, id);
    let mut aliases = Aliases::new(site);
    for (_, name) in names {
        match aliases.follow(&mut an, name, generic) {
            Ok(name) => out.names.push(name),
            Err(at) => {
                undecided = true;
                out.unknown.get_or_insert(at);
            }
        }
    }
    out.by_instance = undecided && an.is_shared();
    out
}

/// What the aliases that processes and subprograms declare stand for.
struct Aliases<'a> {
    /// The package instance the bodies are of, where that is known.
    site: Option<Arc<Instance>>,
    /// The bodies around the one the names are of that declare aliases.
    around: FastMap<Arena, Analyser<'a>>,
    /// The targets followed, with what they end at.
    ends: FastMap<Lsp, (Read, bool)>,
    /// By alias that a subprogram declares, its target or that of one it
    /// names where that is no static name, as its longest static prefix.
    moving: FastMap<Lsp, Prefix>,
}

/// The longest static prefix of the target of an alias, if the target is no
/// static name, or the name for which it is not known.
type Prefix = Result<Option<Lsp>, Lsp>;

impl<'a> Aliases<'a> {
    fn new(site: Option<Arc<Instance>>) -> Self {
        Self {
            site,
            around: FastMap::default(),
            ends: FastMap::default(),
            moving: FastMap::default(),
        }
    }

    /// The name that `name` of the body of `an` is one for, which can be named
    /// outside the subprogram, and whether it is the same in all instances if
    /// the body is `generic`. An alias denotes what its target does (LRM
    /// 6.6.2). An error is a name whose longest static prefix is not known.
    fn follow(
        &mut self,
        an: &mut Analyser<'a>,
        mut name: Lsp,
        generic: bool,
    ) -> Result<(Read, bool), Lsp> {
        let mut passed: Vec<Lsp> = Vec::new();
        let mut seen: FastSet<Lsp> = FastSet::default();
        let end = loop {
            if let Some(end) = self.ends.get(&name) {
                break end.clone();
            }
            let next = self.of(an, name.arena).local_alias(&name);
            let next = match next {
                // A part of an alias is one of what that denotes, whose
                // longest static prefix it has where the call decides it.
                None => match self.moving(an, &name)? {
                    Some(target) => {
                        passed.push(std::mem::replace(&mut name, target));
                        continue;
                    }
                    None => None,
                },
                next => next,
            };
            // An alias of itself is reported where it is declared.
            let next = next.filter(|_| seen.insert(name.clone()));
            let next = match next {
                Some((arena, target)) => self.prefix(an, arena, target)?,
                None => None,
            };
            let Some(next) = next else {
                let at = self.of(an, name.arena);
                let same = !generic || at.is_same_in_instances(&name);
                let object = at.object(&name);
                break ((name, object), same);
            };
            passed.push(std::mem::replace(&mut name, next));
        };
        self.ends
            .extend(passed.into_iter().map(|l| (l, end.clone())));
        Ok(end)
    }

    /// The longest static prefix of `target` in `arena`, if it is a name of a
    /// signal.
    fn prefix(&mut self, an: &mut Analyser<'a>, arena: Arena, target: ExprId) -> Prefix {
        let at = self.of(an, arena);
        let prefix = at.lsp(target);
        at.undecided.take().map_or(Ok(prefix), Err)
    }

    /// The evaluator of the body that `name` is in, where `an` is not.
    fn of<'x>(&'x mut self, an: &'x mut Analyser<'a>, arena: Arena) -> &'x mut Analyser<'a> {
        if arena == an.arena {
            return an;
        }
        let (db, project, site) = (an.db, an.project, &self.site);
        let new = || {
            let site = site.clone().filter(|_| is_subprogram(arena));
            Analyser::of_instance(db, project, arena, site)
        };
        self.around.entry(arena).or_insert_with(new)
    }

    /// For a part of an alias that a subprogram declares, the longest static
    /// prefix of the target of that, or of an alias it goes by, where the
    /// target is no static name (LRM 8.1).
    fn moving(&mut self, an: &mut Analyser<'a>, name: &Lsp) -> Prefix {
        let mut passed: FastSet<Lsp> = FastSet::default();
        let mut name = name.clone();
        let end = loop {
            let at = self.of(an, name.arena);
            let root = at.root_of(&name);
            if passed.contains(&root) {
                break Ok(None);
            }
            let target = at.local_alias(&root);
            let Some((arena, target)) = target.filter(|(a, _)| is_subprogram(*a)) else {
                break Ok(None);
            };
            if let Some(end) = self.moving.get(&root) {
                break end.clone();
            }
            passed.insert(root);
            let prefix = match self.prefix(an, arena, target) {
                Ok(Some(prefix)) => prefix,
                end => break end,
            };
            if prefix.expr != target {
                break Ok(Some(prefix));
            }
            name = prefix;
        };
        self.moving
            .extend(passed.into_iter().map(|l| (l, end.clone())));
        end
    }
}

fn is_subprogram(arena: Arena) -> bool {
    matches!(arena, Arena::Body(BodyId::Subprogram(..)))
}
