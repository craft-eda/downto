//! The signals that the subprograms a process is a parent of read, for the
//! sensitivity set of `all` (LRM 1076-2008 4.3, 11.3).
//!
//! A process is a parent of each subprogram that it calls, and of those that
//! these call in turn. The rule of 11.3 is applied to the statements of each,
//! without the formal signal parameters of the subprogram and its parents. A
//! call counts for the innermost process or subprogram around it, and one in
//! the subtype or the default expression of a parameter for the subprogram that
//! has the parameter, as does one in the header of a generic subprogram. A
//! package instance is a package with the declarations of its uninstantiated
//! package and its body (4.9), so the calls in these count where the instance
//! is declared. One query per subprogram body keeps what the body reads itself
//! and what it calls; the set of a process follows the calls from there, each
//! body once.
//!
//! A pure function adds nothing, whether its body is known or not: neither it
//! nor a subprogram it is a parent of may refer to a signal declared outside
//! (4.3), and a formal generic subprogram that is pure has no impure actual
//! (6.5.7.2). Nor do the bundled packages, which declare no signals.
use super::process::{Analyser, Lsp, in_order};
use crate::base::FastMap;
use crate::base::FastSet;
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{
    self, Actual, BodyId, BodyKey, DeclData, DeclId, DeclKind, Expr, ExprId, ItemTree, ListKind,
    Purity, Scheme, StmtKind, SubprogramForm, Values, Waveforms,
};
use crate::index::FileAstId;
use crate::infer::{Denotes, Fact, Inferred, Via, decl_denotes};
use crate::resolve::{Arena, Container, DeclKey, Def, Res};
use crate::ty::{self, AliasTy, Class, DeclTy, Lang, Overload, Ty, Uninstantiated};

/// A name in a sensitivity set, and the signal it names as a whole, if it is
/// the name of one: one entry of the set does for all such names.
pub(super) type Read = (Lsp, Option<DeclKey>);

/// What the declarations of an uninstantiated package and its body call, for
/// the process or the subprogram that declares an instance of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PackageCalls {
    /// The bodies called that can read a signal, in the order of the text.
    pub calls: Vec<BodyId>,
    /// The uninstantiated packages of the instances declared in it.
    pub held: Vec<Container>,
    /// Whether it calls something that is not known.
    pub unknown: bool,
}

/// What a process or the body of a subprogram reads and calls itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Reads {
    /// The signals its statements add to the set, in the order of the text.
    pub names: Vec<Read>,
    /// The bodies it calls that can read a signal, in the order of the calls.
    pub calls: Vec<BodyId>,
    /// The first place where what it adds is not known.
    pub unknown: Option<Lsp>,
}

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

/// The signals that the subprograms add that `calls` are the bodies of, and
/// those they call, depth first in the order of the calls, and the first
/// place where these are not known.
pub(super) fn called(
    db: &dyn Db,
    project: Project,
    calls: &[BodyId],
    names: &mut Vec<Read>,
) -> Option<Lsp> {
    if calls.len() > KEPT {
        let all = follow(db, project, calls);
        names.extend(all.names);
        return all.unknown;
    }
    let mut unknown = None;
    for b in calls {
        if let (file, ast, Some(key)) = crate::infer::split(Arena::Body(*b)) {
            let one = reached_query(db, project, file, ast, key);
            names.extend(one.names.iter().cloned());
            unknown = unknown.or_else(|| one.unknown.clone());
        }
    }
    unknown
}

/// What a call of the subprogram body `key` adds.
#[salsa::tracked(returns(ref))]
pub fn reached_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Reached {
    match crate::infer::join(file, unit_ast, Some(key)) {
        Arena::Body(id) => follow(db, project, &[id]),
        Arena::Unit(_) => Reached::default(),
    }
}

/// What the calls of the bodies `calls` add, each body once.
fn follow(db: &dyn Db, project: Project, calls: &[BodyId]) -> Reached {
    let mut out = Reached::default();
    let mut seen: FastSet<BodyId> = FastSet::default();
    let mut todo: Vec<BodyId> = calls.iter().rev().copied().collect();
    while let Some(b) = todo.pop() {
        if !seen.insert(b) {
            continue;
        }
        let (file, ast, Some(key)) = crate::infer::split(Arena::Body(b)) else {
            continue;
        };
        let reads = reads_query(db, project, file, ast, key);
        db.note_steps("sensitivity of calls", 1 + reads.calls.len());
        out.names.extend(reads.names.iter().cloned());
        out.unknown = out.unknown.or_else(|| reads.unknown.clone());
        todo.extend(reads.calls.iter().rev().filter(|c| !seen.contains(c)));
    }
    out.names = once(out.names);
    out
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

/// What the subprogram body `key` reads and calls itself.
#[salsa::tracked(returns(ref))]
pub fn reads_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Reads {
    db.note_execution("subprogram_reads");
    let arena = crate::infer::join(file, unit_ast, Some(key));
    let Arena::Body(id) = arena else {
        return Reads::default();
    };
    let mut an = Analyser::new(db, project, arena);
    an.skip_parameters = true;
    let mut names = Vec::new();
    for st in an.body.clone().stmts.iter() {
        an.all_rule(&st.kind, &mut names);
    }
    db.note_steps("process shape", an.body.stmts.len());
    let mut out = parameters(db, project, id, own_calls(&an));
    out.unknown = out.unknown.or(an.unknown.take());
    in_order(&mut names);
    let generic = !names.is_empty() && is_generic(db, project, id);
    let mut aliases = Aliases::default();
    for (_, name) in names {
        let (name, same) = aliases.follow(&mut an, name, generic);
        if same {
            out.names.push(name);
        } else {
            out.unknown.get_or_insert(name.0);
        }
    }
    out
}

/// What the aliases that processes and subprograms declare stand for.
#[derive(Default)]
struct Aliases<'a> {
    /// The bodies around the one the names are of that declare aliases.
    around: FastMap<Arena, Analyser<'a>>,
    /// The targets followed, with what they end at.
    ends: FastMap<Lsp, (Read, bool)>,
}

impl<'a> Aliases<'a> {
    /// The name that `name` of the body of `an` is one for, which can be named
    /// outside the subprogram, and whether it is the same in all instances if
    /// the body is `generic`. An alias denotes what its target does (LRM
    /// 6.6.2).
    fn follow(&mut self, an: &mut Analyser<'a>, mut name: Lsp, generic: bool) -> (Read, bool) {
        let mut passed: Vec<Lsp> = Vec::new();
        let mut seen: FastSet<Lsp> = FastSet::default();
        let (db, project, own) = (an.db, an.project, an.arena);
        let end = loop {
            if let Some(end) = self.ends.get(&name) {
                break end.clone();
            }
            let at = if name.arena == own {
                &mut *an
            } else {
                let new = || Analyser::new(db, project, name.arena);
                self.around.entry(name.arena).or_insert_with(new)
            };
            let next = at.local_alias(&name);
            // An alias of itself is reported where it is declared.
            let next = next.filter(|_| seen.insert(name.clone()));
            let next = next.and_then(|(arena, target)| {
                if arena == own {
                    return an.lsp(target);
                }
                let new = || Analyser::new(db, project, arena);
                self.around.entry(arena).or_insert_with(new).lsp(target)
            });
            let Some(next) = next else {
                let at = self.around.get(&name.arena).unwrap_or(an);
                let same = !generic || at.is_same_in_instances(&name);
                let object = at.object(&name);
                break ((name, object), same);
            };
            passed.push(std::mem::replace(&mut name, next));
        };
        self.ends
            .extend(passed.into_iter().map(|l| (l, end.clone())));
        end
    }
}

/// What the expressions of the body of `an` call.
pub(super) fn own_calls(an: &Analyser<'_>) -> Reads {
    // The subtypes and default expressions of the parameters of the
    // subprograms the body declares are of these.
    let decls = &an.body.decl_data;
    let headers = header_decls(&an.body.locals);
    let mut headers: Vec<_> = headers.into_iter().collect();
    headers.sort_unstable();
    let headers = headers.iter().map(|d| &decls[d.0 as usize]);
    let skipped = parameter_trees(headers, &an.body.exprs);
    let mut calls = Calls::of(an);
    for e in (0..an.body.exprs.len() as u32).map(ExprId) {
        if !skipped.contains(&e) {
            calls.add(e);
        }
    }
    let operators: FastMap<ExprId, &Overload> =
        an.facts.conditions.iter().map(|(e, o)| (*e, o)).collect();
    for st in &an.body.stmts {
        for_each_condition(&st.kind, |c| calls.condition(c, operators.get(&c).copied()));
    }
    for (i, d) in an.body.locals.decls.iter().enumerate() {
        if d.kind == DeclKind::PackageInstance {
            calls.instance(DeclId(i as u32), decls);
        }
    }
    calls.finish(decls)
}

/// The generics and parameters of the subprograms that `tree` declares.
fn header_decls(tree: &ItemTree) -> FastSet<DeclId> {
    let subprogram = |d: &DeclId| matches!(tree.decl(*d).kind, DeclKind::Subprogram { .. });
    (0..tree.decls.len() as u32)
        .map(DeclId)
        .filter(subprogram)
        .flat_map(|d| header(tree, d))
        .collect()
}

/// The generics and parameters of the subprogram `d`.
fn header(tree: &ItemTree, d: DeclId) -> Vec<DeclId> {
    let mut list = tree.interface_decls(d, ListKind::Generic);
    list.extend(tree.parameters(d));
    list
}

/// What the uninstantiated package `package` calls.
#[salsa::tracked(returns(ref))]
pub fn package_calls_query(db: &dyn Db, project: Project, package: Container) -> PackageCalls {
    db.note_execution("package_calls");
    let of = Uninstantiated::Package(package.clone());
    let Some(shape) = ty::shape(db, project, &package, &of) else {
        return PackageCalls {
            unknown: true,
            ..PackageCalls::default()
        };
    };
    let mut out = PackageCalls::default();
    let mut met: FastSet<BodyId> = FastSet::default();
    let body = shape.body.unwrap_or(shape.spec);
    let arenas = std::iter::once(shape.spec).chain((body != shape.spec).then_some(body));
    for arena in arenas {
        with_declarations(db, arena, |tree, data, exprs| {
            let (file, ast, key) = crate::infer::split(arena);
            let table = crate::resolve::table_query(db, file, ast, key);
            let headers = header_decls(tree);
            let path = |i: usize| {
                let (region, _) = table.at.get(i)?;
                table.region_paths.get(region.0 as usize)
            };
            let inside: Vec<DeclId> = (0..data.len())
                .filter(|&i| path(i).is_some_and(|p| shape.holds(arena, p)))
                .map(|i| DeclId(i as u32))
                .filter(|d| !headers.contains(d))
                .collect();
            let mut roots = Vec::new();
            for d in &inside {
                crate::resolve::decl_roots(&data[d.0 as usize], &mut roots);
            }
            let mut trees: Vec<ExprId> = hir::expr_trees(|e| exprs[e.0 as usize].clone(), roots)
                .into_iter()
                .collect();
            trees.sort_unstable();
            db.note_steps("process shape", data.len() + trees.len());
            let found = calls_in(db, project, arena, exprs, trees, data, Reads::default());
            out.unknown |= found.unknown.is_some();
            out.calls
                .extend(found.calls.into_iter().filter(|b| met.insert(*b)));
            for d in inside {
                if tree.decl(d).kind != DeclKind::PackageInstance {
                    continue;
                }
                match table.key(d).and_then(|k| instantiated(db, project, k)) {
                    Some(p) => out.held.push(p),
                    None => out.unknown = true,
                }
            }
        });
    }
    out
}

/// The uninstantiated package of the package instance `k`.
fn instantiated(db: &dyn Db, project: Project, k: &DeclKey) -> Option<Container> {
    match &ty::instance_types(db, project, Container::Decl(k.clone())).of {
        Some(Uninstantiated::Package(Container::Decl(p))) => {
            Some(Container::Decl(p.uninstantiated()))
        }
        Some(Uninstantiated::Package(p)) => Some(p.clone()),
        _ => None,
    }
}

/// Call `f` with the declarations of `arena`, what they are written as and
/// the expressions of these.
fn with_declarations(db: &dyn Db, arena: Arena, f: impl FnOnce(&ItemTree, &[DeclData], &[Expr])) {
    match arena {
        Arena::Unit(u) => {
            let exprs = hir::decl_exprs(db, u);
            f(&hir::item_tree(db, u), &exprs.decls, &exprs.exprs);
        }
        Arena::Body(b) => {
            let body = hir::body(db, b);
            f(&body.locals, &body.decl_data, &body.exprs);
        }
    }
}

/// `out` with the calls of the expressions `trees` of the declarations of
/// `arena`, which are in the order of the text.
fn calls_in(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    exprs: &[Expr],
    trees: Vec<ExprId>,
    data: &[DeclData],
    out: Reads,
) -> Reads {
    if trees.is_empty() {
        return out;
    }
    let mut calls = Calls {
        db,
        exprs,
        project,
        arena,
        facts: &crate::infer::infer_arena(db, project, arena),
        res: &crate::infer::resolution(db, project, arena),
        indexed: None,
        waiting: FastSet::default(),
        found: Vec::new(),
        out,
    };
    for e in trees {
        calls.add(e);
    }
    calls.finish(data)
}

/// The expressions of the subtype indications and defaults of parameters,
/// which each call of their subprogram elaborates (LRM 14.6), and of the
/// generics in its header, without those that are only the name of a type.
fn parameter_trees<'d>(
    parameters: impl Iterator<Item = &'d DeclData>,
    exprs: &[Expr],
) -> FastSet<ExprId> {
    let mut roots = Vec::new();
    for p in parameters {
        if let DeclData::Object { subtype, init } = p {
            if !matches!(exprs[subtype.0 as usize], Expr::Name(_)) {
                roots.push(*subtype);
            }
            roots.extend(*init);
        }
    }
    if roots.is_empty() {
        return FastSet::default();
    }
    hir::expr_trees(|e| exprs[e.0 as usize].clone(), roots)
}

/// Call `f` for each condition of the statement, which the condition operator
/// can be applied to (LRM 9.2.9).
fn for_each_condition(kind: &StmtKind, mut f: impl FnMut(ExprId)) {
    match kind {
        StmtKind::Assert { condition, .. } => f(*condition),
        StmtKind::If { branches } => branches.iter().filter_map(|b| b.0).for_each(f),
        StmtKind::Loop {
            scheme: Scheme::While(c),
            ..
        } => f(*c),
        StmtKind::Next { condition, .. } | StmtKind::Exit { condition, .. } => {
            condition.iter().copied().for_each(f)
        }
        StmtKind::Wait { until, .. } => until.iter().copied().for_each(&mut f),
        StmtKind::SignalAssign {
            value: Waveforms::Conditional(list),
            ..
        } => list.iter().filter_map(|w| w.1).for_each(f),
        StmtKind::VariableAssign {
            value: Values::Conditional(list),
            ..
        }
        | StmtKind::Force {
            value: Values::Conditional(list),
            ..
        } => list.iter().filter_map(|v| v.1).for_each(f),
        _ => {}
    }
}

/// Add the calls in the subtypes and defaults of the parameters and generics
/// of the subprogram whose body is `id` to `out`.
fn parameters(db: &dyn Db, project: Project, id: BodyId, out: Reads) -> Reads {
    let scope = hir::body_scope(db, id);
    let Some(d) = scope.decl else { return out };
    let arena = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
    let mut all = Reads::default();
    with_declarations(db, arena, |tree, data, exprs| {
        let list = header(tree, d);
        let list = list.iter().map(|p| &data[p.0 as usize]);
        let mut trees: Vec<ExprId> = parameter_trees(list, exprs).into_iter().collect();
        trees.sort_unstable();
        all = calls_in(db, project, arena, exprs, trees, &[], out);
    });
    all
}

/// The calls of expressions of an arena.
///
/// Each expression is looked at on its own, by what typing says of it: a call
/// with its subprogram, no call, or not known. An expression typing says
/// nothing of is a part of another, a name that stands for no value, or a
/// call that must not be passed over. So one that names a subprogram waits
/// for the call it is the name in, or for the declaration that takes a
/// subprogram, and is a call where there is none.
struct Calls<'n> {
    db: &'n dyn Db,
    exprs: &'n [Expr],
    project: Project,
    arena: Arena,
    facts: &'n Inferred,
    res: &'n FastMap<ExprId, Res>,
    /// The functions called by the prefixes of indexed names.
    indexed: Option<FastMap<ExprId, &'n Overload>>,
    /// The names of subprograms that are no call yet.
    waiting: FastSet<ExprId>,
    found: Vec<(ExprId, Callee)>,
    out: Reads,
}

/// What a call adds to the set besides its actuals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Callee {
    /// Nothing.
    None,
    /// What this body reads.
    Body(BodyId),
    Unknown,
}

impl<'n> Calls<'n> {
    /// Add what the package instance `d` calls, whose declaration is one of
    /// `data`, and the instances declared in its package, each package once.
    fn instance(&mut self, d: DeclId, data: &[DeclData]) {
        let DeclData::Package {
            uninstantiated: Some(at),
            ..
        } = data[d.0 as usize]
        else {
            return;
        };
        let (db, project) = (self.db, self.project);
        let (file, ast, key) = crate::infer::split(self.arena);
        let table = crate::resolve::table_query(db, file, ast, key);
        let Some(first) = table.key(d).and_then(|k| instantiated(db, project, k)) else {
            self.push(at, Callee::Unknown);
            return;
        };
        let mut seen: FastSet<Container> = FastSet::default();
        let mut todo = vec![first];
        while let Some(p) = todo.pop() {
            let unit = match &p {
                Container::Unit(u) => *u,
                Container::Decl(k) => k.arena.unit(),
            };
            if matches!(unit.file.origin(db), Origin::Bundled(_)) || !seen.insert(p.clone()) {
                continue;
            }
            let found = package_calls_query(db, project, p);
            db.note_steps("sensitivity of calls", 1 + found.calls.len());
            for b in &found.calls {
                self.push(at, Callee::Body(*b));
            }
            if found.unknown {
                self.push(at, Callee::Unknown);
            }
            todo.extend(found.held.iter().rev().cloned());
        }
    }

    fn of(an: &'n Analyser<'_>) -> Self {
        Self {
            db: an.db,
            exprs: &an.body.exprs,
            project: an.project,
            arena: an.arena,
            facts: &an.facts,
            res: &an.res,
            indexed: None,
            waiting: FastSet::default(),
            found: Vec::new(),
            out: Reads::default(),
        }
    }

    /// Add what the expression `e` itself calls, whose operands were added
    /// before it.
    fn add(&mut self, e: ExprId) {
        let x = &self.exprs[e.0 as usize];
        if let Expr::Attribute { prefix, .. } = x
            && self.is_of_an_entity(e)
        {
            self.waiting.remove(prefix);
        }
        let callee = match self.facts.fact(e) {
            Some(Fact::Typed(t)) => match &t.via {
                Via::Overload(o) => Some(self.overload(o)),
                Via::Index => self.indexed_call(e),
                Via::Value
                | Via::Slice
                | Via::Conversion
                | Via::Qualified
                | Via::Element(_)
                | Via::Dereference
                | Via::Attribute(_)
                | Via::Range
                | Via::Subaggregate => None,
            },
            Some(Fact::Deferred(_) | Fact::Error) => Some(self.untyped(x, e)),
            Some(Fact::None) | None => {
                if matches!(x, Expr::Unary { .. } | Expr::Binary { .. }) {
                    self.push(e, Callee::Unknown);
                } else if self.named(e) != Callee::None {
                    self.waiting.insert(e);
                }
                return;
            }
        };
        if let Some(callee) = callee {
            // The name in the call is accounted for.
            if let Expr::Apply { prefix, .. } = x {
                self.waiting.remove(prefix);
            }
            self.push(e, callee);
        }
    }

    /// Whether the prefix of the attribute name `e` can name a subprogram
    /// itself, rather than a value: it can for a user-defined attribute and
    /// for those that give the name or place of an entity (LRM 8.6, 16.2.5).
    fn is_of_an_entity(&self, e: ExprId) -> bool {
        match (self.res.get(&e), &self.exprs[e.0 as usize]) {
            (Some(Res::PredefinedAttribute), Expr::Attribute { designator, .. }) => {
                let name = designator.as_ref().map(|d| d.as_str());
                matches!(name, Some("simple_name" | "instance_name" | "path_name"))
            }
            _ => true,
        }
    }

    fn overload(&self, o: &Overload) -> Callee {
        match o {
            Overload::Decl(k) => self.callee(k),
            // A predefined operation refers to no signal.
            Overload::Implicit(..) => Callee::None,
        }
    }

    /// What the prefix of the indexed name `e` calls, if it is a call without
    /// arguments.
    fn indexed_call(&mut self, e: ExprId) -> Option<Callee> {
        let list = &self.facts.indexed_calls;
        if list.is_empty() {
            return None;
        }
        let new = || list.iter().map(|(e, o)| (*e, o)).collect();
        let o = *self.indexed.get_or_insert_with(new).get(&e)?;
        Some(self.overload(o))
    }

    /// Add what the condition operator that converts the condition `e` calls
    /// (LRM 9.2.9). Typing has no `operator` for a condition of type BOOLEAN,
    /// nor for one it leaves open.
    fn condition(&mut self, e: ExprId, operator: Option<&Overload>) {
        let callee = match (operator, self.facts.fact(e)) {
            (Some(o), Some(Fact::Typed(_))) => self.overload(o),
            (_, Some(Fact::Typed(t))) if self.is_boolean(&t.ty) => Callee::None,
            _ => Callee::Unknown,
        };
        self.push(e, callee);
    }

    fn is_boolean(&self, t: &Ty) -> bool {
        let lang = ty::lang_items_query(self.db, self.project);
        matches!(t, Ty::Decl(k) if lang.of(k) == Some(Lang::Boolean))
    }

    fn push(&mut self, e: ExprId, callee: Callee) {
        if callee != Callee::None {
            self.found.push((e, callee));
        }
    }

    /// The calls, in the order of the text. `data` is of the declarations of
    /// the arena.
    fn finish(mut self, data: &[DeclData]) -> Reads {
        if !self.waiting.is_empty() {
            for d in data {
                subprograms_of(d, |e| {
                    self.waiting.remove(&e);
                });
            }
            for e in std::mem::take(&mut self.waiting) {
                let callee = self.named(e);
                self.push(e, callee);
            }
        }
        self.found.sort_by_key(|f| f.0);
        let mut seen: FastSet<BodyId> = self.out.calls.iter().copied().collect();
        for (e, callee) in self.found {
            match callee {
                Callee::None => {}
                Callee::Body(b) => {
                    if seen.insert(b) {
                        self.out.calls.push(b);
                    }
                }
                Callee::Unknown => {
                    self.out.unknown.get_or_insert(Lsp {
                        arena: self.arena,
                        expr: e,
                    });
                }
            }
        }
        self.out
    }

    /// What the expression `x`, which typing leaves open, can call itself:
    /// what name resolution found, where that is one declaration. Its
    /// operands have facts of their own.
    fn untyped(&self, x: &Expr, e: ExprId) -> Callee {
        match x {
            Expr::Unary { .. } | Expr::Binary { .. } => Callee::Unknown,
            Expr::Apply { prefix, .. } => match &self.exprs[prefix.0 as usize] {
                Expr::Name(_) | Expr::Selected { all: false, .. } => self.left_open(*prefix),
                _ => Callee::None,
            },
            Expr::Name(_) | Expr::Selected { all: false, .. } => self.left_open(e),
            // The parser reports what is missing.
            Expr::Missing
            | Expr::Literal(_)
            | Expr::Physical { .. }
            | Expr::Selected { .. }
            | Expr::Attribute { .. }
            | Expr::External { .. }
            | Expr::Qualified { .. }
            | Expr::Allocator(_)
            | Expr::Aggregate(_)
            | Expr::Paren(_)
            | Expr::Range { .. }
            | Expr::Subtype(_) => Callee::None,
        }
    }

    /// [`Self::named`] for a name that typing leaves open: not known where
    /// name resolution does not tell what it names either.
    fn left_open(&self, name: ExprId) -> Callee {
        match self.res.get(&name) {
            Some(Res::Deferred(_) | Res::Unresolved) | None => {
                if self.is_part_of_an_object(name) {
                    Callee::None
                } else {
                    Callee::Unknown
                }
            }
            Some(_) => self.named(name),
        }
    }

    /// Whether the selected name `e` is an element of an object: the root of
    /// it is an object that has no methods.
    fn is_part_of_an_object(&self, mut e: ExprId) -> bool {
        loop {
            match (&self.exprs[e.0 as usize], self.res.get(&e)) {
                (_, Some(Res::Def(Def::Decl(k)))) => {
                    let t = ty::decl_type(self.db, self.project, k);
                    return matches!(decl_denotes(self.db, self.project, k), Denotes::Object(_))
                        && t.subtype()
                            .and_then(|s| ty::type_def(self.db, self.project, &s.base))
                            .is_some_and(|d| d.class() != Class::Protected);
                }
                (Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. }, _)
                | (Expr::Paren(prefix), _) => e = *prefix,
                _ => return false,
            }
        }
    }

    /// What a call can add that has the name `name`, which can be that of
    /// something else.
    fn named(&self, name: ExprId) -> Callee {
        let one = |d: &Def| match d {
            Def::Decl(k) => match kind_of(self.db, k) {
                Some(
                    DeclKind::Subprogram { .. }
                    | DeclKind::InterfaceSubprogram { .. }
                    | DeclKind::Alias { .. },
                ) => self.callee(k),
                _ => Callee::None,
            },
            _ => Callee::None,
        };
        match self.res.get(&name) {
            Some(Res::Def(d)) => one(d),
            Some(Res::Overloaded(list)) if list.iter().any(|d| one(d) != Callee::None) => {
                Callee::Unknown
            }
            // The formals and the names of elements are no calls.
            _ => Callee::None,
        }
    }

    /// The body a call of `k` executes, where it can read a signal.
    fn callee(&self, k: &DeclKey) -> Callee {
        let (db, project) = (self.db, self.project);
        let k = match called_subprogram(db, project, k) {
            Some(Overload::Decl(k)) => k,
            Some(Overload::Implicit(..)) => return Callee::None,
            None => return Callee::Unknown,
        };
        match kind_of(db, &k) {
            Some(DeclKind::EnumLiteral) => return Callee::None,
            Some(DeclKind::InterfaceSubprogram {
                function: true,
                impure: false,
                ..
            }) => return Callee::None,
            Some(DeclKind::Subprogram {
                function, purity, ..
            }) => {
                if function && purity != Some(Purity::Impure) {
                    return Callee::None;
                }
            }
            _ => return Callee::Unknown,
        }
        if matches!(k.arena.unit().file.origin(db), Origin::Bundled(_)) {
            return Callee::None;
        }
        if crate::infer::is_foreign(db, project, &k) {
            return Callee::Unknown;
        }
        match crate::ir::subprogram_body_query(db, project, k) {
            Some(b) => Callee::Body(b),
            None => Callee::Unknown,
        }
    }
}

/// Call `f` for each expression of a declaration that can name a subprogram
/// without a call of it: the target of an alias, what an instance is of, a
/// default and an actual of a generic subprogram, and a member of a group.
fn subprograms_of(data: &DeclData, mut f: impl FnMut(ExprId)) {
    let mut generic_map = &None;
    match data {
        DeclData::Alias { target, .. } => f(*target),
        DeclData::Subprogram {
            uninstantiated,
            generic_map: map,
            ..
        }
        | DeclData::Package {
            uninstantiated,
            generic_map: map,
        } => {
            uninstantiated.iter().copied().for_each(&mut f);
            generic_map = map;
        }
        DeclData::InterfaceSubprogram { default, .. } => default.iter().copied().for_each(&mut f),
        DeclData::Group { constituents, .. } => constituents.iter().copied().for_each(&mut f),
        _ => {}
    }
    for a in generic_map.iter().flatten() {
        if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
            f(x);
        }
    }
}

/// The subprogram whose parameters and body a call of `k` has: what an alias
/// denotes, and what an instance is of (LRM 4.4, 6.6.3). None where that is
/// not known.
pub(super) fn called_subprogram(db: &dyn Db, project: Project, k: &DeclKey) -> Option<Overload> {
    let mut k = k.uninstantiated();
    let mut kind = kind_of(db, &k);
    if matches!(kind, Some(DeclKind::Alias { .. })) {
        match ty::decl_type(db, project, &k) {
            DeclTy::Alias(AliasTy::Subprogram {
                target: Overload::Decl(target),
                ..
            }) => k = target.uninstantiated(),
            DeclTy::Alias(AliasTy::Subprogram { target, .. }) => return Some(target),
            _ => return None,
        }
        kind = kind_of(db, &k);
    }
    // An instance is a parent where its uninstantiated subprogram is (4.3).
    if let Some(DeclKind::Subprogram {
        form: SubprogramForm::Instance,
        ..
    }) = kind
    {
        k = ty::instantiated_subprogram(db, project, &k)?;
    }
    Some(Overload::Decl(k))
}

fn kind_of(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    crate::resolve::decl_kind_query(db, k.arena.unit().file, k.uninstantiated())
}

/// Whether the subprogram body `id` is of an uninstantiated subprogram or
/// package, or in one: its names are those of no elaborated declaration.
fn is_generic(db: &dyn Db, project: Project, id: BodyId) -> bool {
    let mut at = Some(id);
    while let Some(b) = at {
        let scope = hir::body_scope(db, b);
        let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let (file, ast, key) = crate::infer::split(arena);
        let table = crate::resolve::table_query(db, file, ast, key);
        let Some(k) = scope.decl.and_then(|d| table.key(d)) else {
            return false;
        };
        if matches!(
            kind_of(db, k),
            Some(DeclKind::Subprogram { generic: true, .. })
        ) || crate::eval::by_uninstantiated(db, project, k, &|_| false)
        {
            return true;
        }
        at = scope.parent;
    }
    false
}
