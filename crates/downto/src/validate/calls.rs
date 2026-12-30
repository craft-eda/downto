//! What the process or subprogram body itself calls and reads (LRM
//! 1076-2008 4.3, 6.5.2, 11.3).
//!
//! A call counts for the innermost process or subprogram around it, and one in
//! the subtype or the default expression of a parameter for the subprogram that
//! has the parameter, as does one in the header of a generic subprogram. A
//! package instance is a package with the declarations of its uninstantiated
//! package and its body (4.9), so the calls in these count where the instance
//! is declared.
//!
//! A pure function is left out, whether its body is known or not: neither it
//! nor a subprogram it is a parent of may refer to a signal declared outside
//! (4.3), and a formal generic subprogram that is pure has no impure actual
//! (6.5.7.2). So are the subprograms of the bundled packages, which declare no
//! signals.
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{
    self, Actual, BodyId, BodyKey, DeclData, DeclId, DeclKind, Expr, ExprId, ItemTree, ListKind,
    Mode, Purity, Scheme, StmtKind, SubprogramForm, Values, Waveforms,
};
use crate::index::FileAstId;
use crate::infer::{
    self, Denotes, Fact, Inferred, ObjClass, Origin as ObjOrigin, Via, decl_denotes,
};
use crate::resolve::{Arena, Container, DeclKey, Def, Res};
use crate::ty::{self, AliasTy, Class, DeclTy, Lang, Overload, Ty, Uninstantiated};
use std::sync::Arc;

/// An expression of an arena.
pub type Place = (Arena, ExprId);

/// A call of a subprogram that can read a signal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Call {
    /// The body it executes.
    pub body: BodyId,
    /// What it names, as typing has it: also an alias, or an instance.
    pub key: DeclKey,
    pub at: ExprId,
    /// For a call that the declarations of a package instance hold, where it
    /// is.
    pub within: Option<Within>,
}

/// The place of a call in a package instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Within {
    /// The instance that the body declares.
    pub instance: DeclKey,
    /// Its uninstantiated package, then that of each instance around the call
    /// that is declared in the one before.
    pub packages: Arc<[Container]>,
}

/// What the declarations of an uninstantiated package and its body call, for
/// the process or the subprogram that declares an instance of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PackageCalls {
    /// In the order of the text.
    pub calls: Vec<Call>,
    /// The uninstantiated packages of the instances declared in it.
    pub held: Vec<Container>,
    /// Whether it calls something that is not known.
    pub unknown: bool,
}

/// What a process or the body of a subprogram calls and reads itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct BodyCalls {
    /// What it calls that can read a signal, in the order of the calls, each
    /// declaration once.
    pub calls: Vec<Call>,
    /// The calls of formal generic subprograms that can have an actual that
    /// reads a signal, each with how many of `calls` are before it.
    pub formals: Vec<(usize, DeclKey, ExprId)>,
    /// The first call of a subprogram that is not known.
    pub unknown: Option<Place>,
    /// For the body of a subprogram, where it first reads a signal that is
    /// declared explicitly, or an implicit signal of one, but for its formal
    /// parameters and those of its parents.
    pub reads: Option<ExprId>,
}

/// What the process or subprogram body `id` calls and reads itself.
pub(crate) fn body_calls(db: &dyn Db, project: Project, id: BodyId) -> &BodyCalls {
    static NONE: BodyCalls = BodyCalls {
        calls: Vec::new(),
        formals: Vec::new(),
        unknown: None,
        reads: None,
    };
    match infer::split(Arena::Body(id)) {
        (file, ast, Some(key)) => body_calls_query(db, project, file, ast, key),
        _ => &NONE,
    }
}

/// See [`body_calls`].
#[salsa::tracked(returns(ref))]
pub fn body_calls_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> BodyCalls {
    db.note_execution("body_calls");
    let arena = infer::join(file, unit_ast, Some(key));
    let Arena::Body(id) = arena else {
        return BodyCalls::default();
    };
    let body = &*hir::body(db, id);
    let facts = &*infer::infer_arena(db, project, arena);
    let res = &infer::resolution(db, project, arena);
    // The subtypes and default expressions of the parameters of the
    // subprograms the body declares are of these.
    let decls = &body.decl_data;
    let headers = header_decls(&body.locals);
    let mut headers: Vec<_> = headers.into_iter().collect();
    headers.sort_unstable();
    let headers = headers.iter().map(|d| &decls[d.0 as usize]);
    let skipped = parameter_trees(headers, &body.exprs);
    let mut calls = Calls {
        db,
        exprs: &body.exprs,
        project,
        arena,
        facts,
        res,
        indexed: None,
        waiting: FastSet::default(),
        found: Vec::new(),
        out: BodyCalls::default(),
    };
    for e in (0..body.exprs.len() as u32).map(ExprId) {
        if !skipped.contains(&e) {
            calls.add(e);
        }
    }
    let operators: FastMap<ExprId, &Overload> =
        facts.conditions.iter().map(|(e, o)| (*e, o)).collect();
    for st in &body.stmts {
        for_each_condition(&st.kind, |c| calls.condition(c, operators.get(&c).copied()));
    }
    for (i, d) in body.locals.decls.iter().enumerate() {
        if d.kind == DeclKind::PackageInstance {
            calls.instance(DeclId(i as u32), decls);
        }
    }
    let out = calls.finish(decls);
    if !matches!(id, BodyId::Subprogram(..)) {
        return out;
    }
    let mut out = parameters(db, project, id, out);
    out.reads = signal_read(db, project, body, facts, res, &skipped);
    out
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
    let mut met: FastSet<DeclKey> = FastSet::default();
    let body = shape.body.unwrap_or(shape.spec);
    let arenas = std::iter::once(shape.spec).chain((body != shape.spec).then_some(body));
    for arena in arenas {
        with_declarations(db, arena, |tree, data, exprs| {
            let (file, ast, key) = infer::split(arena);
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
            let found = calls_in(db, project, arena, exprs, trees, data, BodyCalls::default());
            out.unknown |= found.unknown.is_some() || !found.formals.is_empty();
            out.calls.extend(
                found
                    .calls
                    .into_iter()
                    .filter(|c| met.insert(c.key.clone())),
            );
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
    out: BodyCalls,
) -> BodyCalls {
    if trees.is_empty() {
        return out;
    }
    let mut calls = Calls {
        db,
        exprs,
        project,
        arena,
        facts: &infer::infer_arena(db, project, arena),
        res: &infer::resolution(db, project, arena),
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
fn parameters(db: &dyn Db, project: Project, id: BodyId, out: BodyCalls) -> BodyCalls {
    let scope = hir::body_scope(db, id);
    let Some(d) = scope.decl else { return out };
    let arena = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
    let mut all = BodyCalls::default();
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
    found: Vec<(ExprId, Callee, Option<Within>)>,
    out: BodyCalls,
}

/// What a call adds to the set besides its actuals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Callee {
    /// Nothing.
    None,
    /// What this body reads, of the subprogram that is named.
    Body(BodyId, DeclKey),
    /// What the actual of this formal generic subprogram reads.
    Formal(DeclKey),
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
        let (file, ast, key) = infer::split(self.arena);
        let table = crate::resolve::table_query(db, file, ast, key);
        let Some(first) = table.key(d).and_then(|k| instantiated(db, project, k)) else {
            self.push(at, Callee::Unknown);
            return;
        };
        let Some(k) = table.key(d) else { return };
        let mut seen: FastSet<Container> = FastSet::default();
        let mut todo: Vec<Arc<[Container]>> = vec![Arc::from([first])];
        while let Some(packages) = todo.pop() {
            let Some(p) = packages.last() else { continue };
            let unit = match p {
                Container::Unit(u) => *u,
                Container::Decl(k) => k.arena.unit(),
            };
            if matches!(unit.file.origin(db), Origin::Bundled(_)) || !seen.insert(p.clone()) {
                continue;
            }
            let found = package_calls_query(db, project, p.clone());
            db.note_steps("sensitivity of calls", 1 + found.calls.len());
            for c in &found.calls {
                // One in an instance that the package declares is there.
                let within = Within {
                    instance: k.clone(),
                    packages: packages.clone(),
                };
                let callee = Callee::Body(c.body, c.key.clone());
                self.found.push((at, callee, Some(within)));
            }
            if found.unknown {
                self.push(at, Callee::Unknown);
            }
            for p in found.held.iter().rev() {
                todo.push(packages.iter().chain([p]).cloned().collect());
            }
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
            self.found.push((e, callee, None));
        }
    }

    /// The calls, in the order of the text. `data` is of the declarations of
    /// the arena.
    fn finish(mut self, data: &[DeclData]) -> BodyCalls {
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
        let once = |c: &Call| (c.key.clone(), c.within.clone());
        let mut seen: FastSet<_> = self.out.calls.iter().map(once).collect();
        for (at, callee, within) in self.found {
            match callee {
                Callee::None => {}
                Callee::Body(body, key) => {
                    let call = Call {
                        body,
                        key,
                        at,
                        within,
                    };
                    if seen.insert(once(&call)) {
                        self.out.calls.push(call);
                    }
                }
                Callee::Formal(k) => self.out.formals.push((self.out.calls.len(), k, at)),
                Callee::Unknown => {
                    self.out.unknown.get_or_insert((self.arena, at));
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

    /// See [`callee`].
    fn callee(&self, k: &DeclKey) -> Callee {
        callee(self.db, self.project, k)
    }
}

/// The body a call of `k` executes, where it can read a signal, or the formal
/// generic subprogram it is of.
pub(crate) fn callee(db: &dyn Db, project: Project, k: &DeclKey) -> Callee {
    let named = k;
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
        Some(DeclKind::InterfaceSubprogram { .. }) => return Callee::Formal(k),
        _ => return Callee::Unknown,
    }
    if matches!(k.arena.unit().file.origin(db), Origin::Bundled(_)) {
        return Callee::None;
    }
    if infer::is_foreign(db, project, &k) {
        return Callee::Unknown;
    }
    match crate::ir::subprogram_body_query(db, project, k) {
        Some(b) => Callee::Body(b, named.clone()),
        None => Callee::Unknown,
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
pub(crate) fn called_subprogram(db: &dyn Db, project: Project, k: &DeclKey) -> Option<Overload> {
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

pub(super) fn kind_of(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    crate::resolve::decl_kind_query(db, k.arena.unit().file, k.uninstantiated())
}

/// Whether the subprogram body `id` is of an uninstantiated subprogram or
/// package, or in one: its names are those of no elaborated declaration.
pub(crate) fn is_generic(db: &dyn Db, project: Project, id: BodyId) -> bool {
    let mut at = Some(id);
    while let Some(b) = at {
        let scope = hir::body_scope(db, b);
        let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let (file, ast, key) = infer::split(arena);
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

/// Whether the subprogram body `id` is of an uninstantiated subprogram, or in
/// one.
pub(crate) fn in_generic_subprogram(db: &dyn Db, id: BodyId) -> bool {
    let mut at = Some(id);
    while let Some(b) = at {
        let scope = hir::body_scope(db, b);
        let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let (file, ast, key) = infer::split(arena);
        let table = crate::resolve::table_query(db, file, ast, key);
        let kind = scope.decl.and_then(|d| kind_of(db, table.key(d)?));
        if let Some(DeclKind::Subprogram { generic: true, .. }) = kind {
            return true;
        }
        at = scope.parent;
    }
    false
}

/// The actuals of the procedure call `e` with the mode of the formal each is
/// associated with and whether it is of class signal, None where the formal is
/// not known.
pub(crate) fn actuals_of(
    db: &dyn Db,
    project: Project,
    exprs: &[Expr],
    facts: &Inferred,
    res: &FastMap<ExprId, Res>,
    e: ExprId,
) -> Vec<(ExprId, Option<(Mode, bool)>)> {
    let Expr::Apply { args, .. } = &exprs[e.0 as usize] else {
        return Vec::new();
    };
    let formals = formals(db, project, exprs, facts, res, e).unwrap_or_default();
    // The formals by name, for named association.
    let by_name: FastMap<&Name, usize> = formals
        .iter()
        .enumerate()
        .filter_map(|(i, p)| Some((p.0.as_ref()?, i)))
        .collect();
    let mut out = Vec::new();
    for (i, a) in args.iter().enumerate() {
        let Actual::Expr(x) = a.actual else { continue };
        let i = match a.formal {
            None => Some(i),
            Some(f) => formal(exprs, f, &by_name),
        };
        let f = i.and_then(|i| formals.get(i));
        out.push((x, f.map(|p| (p.1, p.2))));
    }
    out
}

/// The formal in the formal part `f`: the formal itself, an element or a
/// slice of it, or any of them in a conversion (LRM 6.5.7.1).
fn formal(exprs: &[Expr], f: ExprId, by_name: &FastMap<&Name, usize>) -> Option<usize> {
    let mut converted = f;
    loop {
        let mut root = converted;
        while let Expr::Apply { prefix, .. } | Expr::Selected { prefix, .. } =
            &exprs[root.0 as usize]
        {
            root = *prefix;
        }
        if let Expr::Name(n) = &exprs[root.0 as usize]
            && let Some(i) = by_name.get(n)
        {
            return Some(*i);
        }
        match &exprs[converted.0 as usize] {
            Expr::Apply { args, .. } => match args.as_slice() {
                [
                    hir::Assoc {
                        actual: Actual::Expr(x),
                        ..
                    },
                ] => converted = *x,
                _ => return None,
            },
            _ => return None,
        }
    }
}

/// The formals of the procedure a call names: name, mode, and whether of class
/// signal. None where typing leaves open what is called and name resolution
/// finds more than one subprogram, or none.
fn formals(
    db: &dyn Db,
    project: Project,
    exprs: &[Expr],
    facts: &Inferred,
    res: &FastMap<ExprId, Res>,
    e: ExprId,
) -> Option<Vec<(Option<Name>, Mode, bool)>> {
    let via = match facts.fact(e) {
        Some(Fact::Typed(t)) => Some(&t.via),
        _ => None,
    };
    let signal = |class| class == hir::ObjectClass::Signal;
    let named = |k: &DeclKey| called_subprogram(db, project, k);
    let called = match (via, &exprs[e.0 as usize]) {
        (Some(Via::Overload(Overload::Decl(k))), _) => named(k)?,
        (Some(Via::Overload(o)), _) => o.clone(),
        (None, Expr::Apply { prefix, .. }) => match res.get(prefix)? {
            Res::Def(Def::Decl(k)) => named(k)?,
            _ => return None,
        },
        _ => return None,
    };
    let base = match called {
        Overload::Decl(k) => k,
        Overload::Implicit(t, i) => {
            let ops = crate::ty::implicit_ops(db, project, &t);
            let params = ops.get(i as usize)?.params.iter();
            let one = |p: &crate::ty::OpParam| (Some(Name::new(p.name)), p.mode, signal(p.class));
            return Some(params.map(one).collect());
        }
    };
    let (file, ast, key) = infer::split(base.arena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let d = table.find(&base)?;
    let owned;
    let arena_body;
    let tree: &hir::ItemTree = match base.arena {
        Arena::Unit(u) => {
            owned = hir::item_tree(db, u);
            &owned
        }
        Arena::Body(b) => {
            arena_body = hir::body(db, b);
            &arena_body.locals
        }
    };
    let one = |p| {
        let decl = tree.decl(p);
        match decl.kind {
            DeclKind::InterfaceObject { class, mode, .. } => {
                (decl.name.clone(), mode, signal(class))
            }
            _ => (decl.name.clone(), Mode::In, false),
        }
    };
    Some(tree.parameters(d).into_iter().map(one).collect())
}

/// Where a subprogram body first reads a signal that is declared explicitly,
/// or an implicit signal of one, other than a formal parameter (LRM 6.5.2,
/// 11.3). `skipped` are the expressions of the parameters of the subprograms
/// it declares.
///
/// A name is read where it is evaluated, where it is the actual for a formal
/// of mode in or inout, and where it is the prefix of an attribute that reads
/// it. It is not where it is the target of an assignment, the prefix of
/// another attribute, the object of an alias or a formal, nor where the formal
/// of a call is not known.
fn signal_read(
    db: &dyn Db,
    project: Project,
    body: &hir::Body,
    facts: &Inferred,
    res: &FastMap<ExprId, Res>,
    skipped: &FastSet<ExprId>,
) -> Option<ExprId> {
    let ids = || (0..body.exprs.len() as u32).map(ExprId);
    let mut signals = ids().filter(|e| {
        !skipped.contains(e)
            && !matches!(facts.fact(*e), Some(Fact::Error))
            && explicit_signal(db, project, &body.exprs, res, *e)
    });
    let first = signals.next()?;
    let mut unread = Vec::new();
    for e in &body.exprs {
        match e {
            Expr::Attribute {
                prefix, designator, ..
            } if !infer::reads_prefix(designator.as_ref()) => unread.push(*prefix),
            Expr::Apply { args, .. } => unread.extend(args.iter().filter_map(|a| a.formal)),
            _ => {}
        }
    }
    for d in &body.decl_data {
        if let DeclData::Alias { target, .. } = d {
            unread.push(*target);
        }
    }
    for s in &body.stmts {
        match &s.kind {
            StmtKind::SignalAssign { target, .. }
            | StmtKind::Force { target, .. }
            | StmtKind::Release { target, .. }
            | StmtKind::VariableAssign { target, .. } => unread.push(*target),
            StmtKind::Call(e) | StmtKind::InstanceOrCall(e) => {
                let actuals = actuals_of(db, project, &body.exprs, facts, res, *e);
                let read =
                    |f: &Option<(Mode, bool)>| matches!(f, Some((Mode::In | Mode::Inout, _)));
                unread.extend(actuals.iter().filter(|(_, f)| !read(f)).map(|a| a.0));
            }
            _ => {}
        }
    }
    // The names along each, not the indices in it.
    let mut names: FastSet<ExprId> = FastSet::default();
    while let Some(e) = unread.pop() {
        names.insert(e);
        match body.expr(e) {
            Expr::Selected { prefix, .. }
            | Expr::Apply { prefix, .. }
            | Expr::Attribute { prefix, .. } => unread.push(*prefix),
            Expr::Paren(x) => unread.push(*x),
            Expr::Aggregate(list) => unread.extend(list.iter().map(|el| el.value)),
            _ => {}
        }
    }
    std::iter::once(first)
        .chain(signals)
        .find(|e| !names.contains(e))
}

/// Whether the expression `e` is the name of a signal as a whole that is
/// declared explicitly, or of an implicit signal of one, but for a formal
/// parameter.
fn explicit_signal(
    db: &dyn Db,
    project: Project,
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    e: ExprId,
) -> bool {
    match &exprs[e.0 as usize] {
        // GUARD can be implicit, which only elaboration tells.
        Expr::External {
            class: hir::ExternalClass::Signal,
            path,
            ..
        } => (path.segments.last())
            .is_some_and(|s| s.name.as_ref().is_some_and(|n| n.as_str() != "guard")),
        Expr::Name(_) | Expr::Selected { .. } => {
            let Some(Res::Def(Def::Decl(k))) = res.get(&e) else {
                return false;
            };
            let Denotes::Object(o) = decl_denotes(db, project, k) else {
                return false;
            };
            if o.class != ObjClass::Signal {
                return false;
            }
            match o.origin {
                ObjOrigin::Parameter => false,
                _ if matches!(kind_of(db, k), Some(DeclKind::Alias { .. })) => {
                    alias_of_signal(db, project, k)
                }
                origin => origin != ObjOrigin::Implicit,
            }
        }
        _ => false,
    }
}

/// Whether the alias `k` of a signal, or of an implicit one, is one of an
/// explicitly declared signal that is no formal parameter.
fn alias_of_signal(db: &dyn Db, project: Project, k: &DeclKey) -> bool {
    let k = k.uninstantiated();
    let (file, ast, key) = infer::split(k.arena);
    let Some(d) = crate::resolve::table_query(db, file, ast, key).find(&k) else {
        return false;
    };
    let mut found = false;
    with_declarations(db, k.arena, |_, data, exprs| {
        let Some(DeclData::Alias { target, .. }) = data.get(d.0 as usize) else {
            return;
        };
        let res = &infer::resolution(db, project, k.arena);
        let mut e = *target;
        // An expanded name has its declaration at its last suffix.
        while !matches!(res.get(&e), Some(Res::Def(_))) {
            match &exprs[e.0 as usize] {
                Expr::Selected { prefix, .. }
                | Expr::Apply { prefix, .. }
                | Expr::Attribute { prefix, .. }
                | Expr::Paren(prefix) => e = *prefix,
                _ => break,
            }
        }
        // An alias stands before what it is of, but for one with an error.
        let itself = matches!(res.get(&e), Some(Res::Def(Def::Decl(t))) if t.uninstantiated() == k);
        found = !itself && explicit_signal(db, project, exprs, res, e);
    });
    found
}
