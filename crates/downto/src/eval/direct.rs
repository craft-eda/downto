//! The direct evaluator in static mode: it walks typed HIR and computes the
//! value of static expressions built from literals, constants, predefined
//! operators, conversions, qualified expressions, indexed names, slices and
//! the predefined attributes of scalar and array subtypes (LRM 9.4).
//!
//! Static mode is pure and knows constants only. A generic, a signal, a
//! variable, a deferred constant, a function call, an aggregate or an
//! access value is not static here: the expression that names one is
//! deferred with that reason, never diagnosed. A constant is evaluated in
//! the arena that declares it, once ([`super::arena_values`]); other arenas
//! read its value, so an error in an initial value is reported once, where
//! it is.
use super::literal;
use super::ops::{self, Arith, Fault, Logic, Matching, Shift, code};
use super::subtype::{ArraySub, Kind, Num, Range, RecordSub, Scalar, Sub};
use super::value::{ArrayData, ArrayVal, Bounds, Dir, Real, Value};
use super::{ArenaValues, Const, DeclVal, Issue, Stop, Why};
use crate::base::{Name, Severity};
use crate::db::{Db, Project};
use crate::hir::{
    self, Actual, Assoc, BinaryOp, Constraint, DeclData, DeclId, DeclKind, Direction, Expr, ExprId,
    ItemTree, Literal, TypeDef as HirTypeDef, UnaryOp,
};
use crate::infer::{Deferral, Fact, Inferred, Typed, Via, infer_arena};
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey, Def, Res, Site, Table, table_query};
use crate::ty::{self, DeclTy, Lang, LangItems, Overload, Ty, TypeDef, TypeKind};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

mod ahead;
#[cfg(test)]
pub(crate) use ahead::AHEAD_OFF;
mod chain;
mod names;

type R<T> = Result<T, Stop>;

/// An arithmetic operator, the kinds of its parameter types and the range
/// of the base type of its result.
type ArithSig = (Arith, (Option<Kind>, Option<Kind>), (i64, i64));

/// A predefined operation: its name, parameter types and result type.
struct OpSig {
    name: Name,
    params: Vec<Ty>,
    result: Ty,
    /// For an arithmetic operator: the operator, the kinds of the
    /// parameter types and the range of the result's base type.
    arith: Option<ArithSig>,
}

/// The expressions and declarations of the arena being evaluated.
enum Src {
    Unit(Arc<hir::DeclExprs>, Arc<ItemTree>),
    Body(Arc<hir::Body>),
}

impl Src {
    fn expr(&self, e: ExprId) -> &Expr {
        static MISSING: Expr = Expr::Missing;
        let list = match self {
            Src::Unit(x, _) => &x.exprs,
            Src::Body(b) => &b.exprs,
        };
        list.get(e.0 as usize).unwrap_or(&MISSING)
    }

    fn tree(&self) -> &ItemTree {
        match self {
            Src::Unit(_, t) => t,
            Src::Body(b) => &b.locals,
        }
    }

    fn data(&self, d: DeclId) -> Option<&DeclData> {
        match self {
            Src::Unit(x, _) => x.decls.get(d.0 as usize),
            Src::Body(b) => b.decl_data.get(d.0 as usize),
        }
    }
}

/// What static evaluation knows of a type.
#[derive(Debug, Clone)]
pub(crate) struct TypeInfo {
    pub def: Option<TypeDef>,
    pub kind: Option<Kind>,
    /// The range of the anonymous base type of a discrete or physical type.
    pub base: (i64, i64),
    /// The first subtype: the range of a scalar type, the index subtypes
    /// and element subtype of an array type.
    pub first: Option<Sub>,
    pub literals: Arc<[Name]>,
    positions: HashMap<Name, u32>,
}

impl TypeInfo {
    fn lang(&self) -> Option<Lang> {
        self.def.as_ref().and_then(|d| d.lang)
    }

    /// The position of enumeration literal `n`.
    pub(crate) fn position(&self, n: &Name) -> Option<u32> {
        self.positions.get(n).copied()
    }
}

/// The memo of the arena's own declarations.
pub(super) enum Own {
    /// Evaluated on demand, inside [`super::arena_values`].
    Lazy(Vec<Slot>),
    /// The finished result of the arena.
    Done(Arc<ArenaValues>),
}

#[derive(Clone)]
pub(super) enum Slot {
    Todo,
    Busy,
    Done(DeclVal),
    /// The value in [`Ev::shared`], which no instance changes.
    Shared,
}

/// What evaluation reads of one arena: its expressions and declarations,
/// their typing and their resolution. The evaluator works in the arena of
/// the declarations it evaluates and, while it interprets a call, in the
/// arena of each body it executes.
pub(crate) struct Cx {
    pub(crate) arena: Arena,
    src: Src,
    infer: Arc<Inferred>,
    names: Arc<ArenaNames>,
    table: Arc<Table>,
}

/// The resolution and typing facts of the expressions of an arena that
/// evaluation reads.
#[salsa::tracked(returns(clone), no_eq)]
pub(crate) fn arena_names_query(
    db: &dyn Db,
    project: Project,
    file: crate::db::SourceFile,
    unit_ast: crate::index::FileAstId,
    key: Option<crate::hir::BodyKey>,
) -> Arc<ArenaNames> {
    let arena = crate::infer::join(file, unit_ast, key);
    let resolved = ty::narrowed(db, project, arena);
    let mut res = FastMap::default();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
        }
    }
    let infer = infer_arena(db, project, arena);
    for (e, k) in &infer.choices {
        res.insert(*e, Res::Def(Def::Decl(k.clone())));
    }
    let bad_aggregates = infer
        .issues
        .iter()
        .filter(|i| {
            i.code == crate::infer::code::AGGREGATE || i.code == crate::infer::code::NO_ELEMENT
        })
        .map(|i| i.expr)
        .collect();
    let rules = crate::infer::static_rules(db, project, arena);
    let not_static = (infer.issues.iter())
        .filter(|i| i.code == crate::infer::code::DEFAULT)
        .chain((rules.issues.iter()).filter(|i| i.code == crate::infer::code::NOT_STATIC))
        .map(|i| i.expr)
        .collect();
    // The constraints typing rejected: those of declarations, typed with
    // their arena, and those of the actuals of generic types, typed with
    // the expressions.
    let declared = ty::arena_types(db, project, arena);
    let bad_constraints = infer
        .issues
        .iter()
        .filter(|i| i.code == ty::code::CONSTRAINT)
        .map(|i| i.expr)
        .chain(declared.issues.iter().filter_map(|i| match i.at {
            ty::At::Expr(e) if i.code == ty::code::CONSTRAINT => Some(e),
            _ => None,
        }))
        .collect();
    Arc::new(ArenaNames {
        res,
        bad_aggregates,
        not_static,
        bad_constraints,
    })
}

/// What evaluation reads of the resolution and typing of the expressions of
/// one arena, computed once per arena rather than once per evaluator.
pub(crate) struct ArenaNames {
    res: FastMap<ExprId, Res>,
    /// Expressions at which typing reported an aggregate or record element
    /// error (DT0319, DT0316): their aggregates have no value.
    pub(super) bad_aggregates: crate::base::FastSet<ExprId>,
    /// Expressions, ranges and subtypes that typing reported as not static
    /// enough for their place (DT0386, LRM 9.4), and default expressions
    /// of interface objects that cannot have one (DT0389, LRM 6.5.2): they
    /// are not evaluated there, so the evaluator reports nothing about them
    /// and a call that omits such an actual is deferred.
    pub(super) not_static: crate::base::FastSet<ExprId>,
    /// Type marks and ranges of subtype indications at which typing
    /// reported a constraint that does not fit (DT0309): the subtype such
    /// an indication denotes is not known.
    pub(super) bad_constraints: crate::base::FastSet<ExprId>,
}

impl ArenaNames {
    /// The declaration the name `e` denotes.
    pub(super) fn decl(&self, e: ExprId) -> Option<&DeclKey> {
        match self.res.get(&e)? {
            Res::Def(Def::Decl(k)) => Some(k),
            _ => None,
        }
    }

    /// The declarations the expressions of the arena name.
    pub(super) fn decls(&self) -> impl Iterator<Item = &DeclKey> {
        self.res.values().filter_map(|r| match r {
            Res::Def(Def::Decl(k)) => Some(k),
            _ => None,
        })
    }
}

impl ArenaNames {
    /// The design units the expressions of the arena name.
    pub(super) fn units(&self) -> impl Iterator<Item = crate::index::UnitSource> {
        self.res.values().filter_map(|r| match r {
            Res::Def(Def::Unit(u)) => Some(*u),
            _ => None,
        })
    }
}

impl Cx {
    pub(crate) fn new(db: &dyn Db, project: Project, arena: Arena) -> Self {
        let (file, ast, key) = crate::infer::split(arena);
        Self {
            arena,
            src: arena_parts(db, arena),
            infer: infer_arena(db, project, arena),
            names: arena_names_query(db, project, file, ast, key),
            table: table_query(db, file, ast, key),
        }
    }

    pub(super) fn bad_aggregates(&self) -> &crate::base::FastSet<ExprId> {
        &self.names.bad_aggregates
    }

    pub(super) fn not_static(&self) -> &crate::base::FastSet<ExprId> {
        &self.names.not_static
    }

    pub(crate) fn expr_at(&self, e: ExprId) -> Expr {
        self.src.expr(e).clone()
    }

    pub(crate) fn expr_ref(&self, e: ExprId) -> &Expr {
        self.src.expr(e)
    }

    pub(crate) fn table_find(&self, key: &DeclKey) -> Option<DeclId> {
        self.table.find(key)
    }

    pub(crate) fn res_of(&self, e: ExprId) -> Option<&Res> {
        self.names.res.get(&e)
    }

    /// The formal that the formal part `f` of a generic map names, and
    /// whether as a whole.
    pub(super) fn formal_of(&self, f: ExprId) -> Option<(DeclKey, bool)> {
        ty::named_formal(|e| self.expr_ref(e), |e| self.res_of(e), f)
    }

    pub(crate) fn table_key(&self, d: DeclId) -> Option<DeclKey> {
        self.table.key(d).cloned()
    }

    pub(crate) fn tree(&self) -> &ItemTree {
        self.src.tree()
    }

    /// The expressions of the arena that name a declaration, with it.
    pub(crate) fn decl_uses(&self) -> impl Iterator<Item = (ExprId, &DeclKey)> {
        self.names.res.iter().filter_map(|(e, r)| match r {
            Res::Def(Def::Decl(k)) => Some((*e, k)),
            _ => None,
        })
    }

    pub(crate) fn expr_count(&self) -> usize {
        match &self.src {
            Src::Unit(x, _) => x.exprs.len(),
            Src::Body(b) => b.exprs.len(),
        }
    }
}

pub(crate) struct Ev<'a> {
    pub(super) db: &'a dyn Db,
    pub(super) project: Project,
    /// The arena whose declarations this evaluator evaluates.
    root: Arena,
    /// The arena whose expressions are being evaluated.
    pub(super) cx: Rc<Cx>,
    pub(super) root_cx: Rc<Cx>,
    pub(super) cxs: FastMap<Arena, Rc<Cx>>,
    pub(super) lang: Arc<LangItems>,
    pub(super) own: Own,
    /// The values static evaluation computed for the arena, which the
    /// slots marked [`Slot::Shared`] read instead of holding a copy.
    pub(super) shared: Option<Arc<ArenaValues>>,
    /// While an instance is elaborated: the values of its generics and of
    /// the declarations that depend on them, read before anything else.
    pub(super) env: Option<Rc<super::env::Env>>,
    types: FastMap<Ty, R<Arc<TypeInfo>>>,
    recent: Vec<(Ty, R<Arc<TypeInfo>>)>,
    /// The predefined operation of each operator expression, by arena.
    ops: FastMap<(Arena, ExprId), Rc<OpSig>>,
    pub issues: Vec<Issue>,
    /// The effects of evaluating each declaration of this arena that has
    /// any, in the order they happened.
    pub effects: Vec<(DeclId, Arc<[super::Effect]>)>,
    /// Set while evaluating an expression that is globally but not
    /// locally static, such as a literal of type TIME (LRM 9.4.2 a).
    pub global: bool,
    /// Per declaration, why its elaboration depends on more than the
    /// elaboration of its design unit; see [`conditional`].
    pub(super) conditional: Vec<Option<Why>>,
    /// Per declaration of this arena, whether it is a type or subtype
    /// whose evaluation met a globally static part, as a bound of type
    /// TIME: such a subtype is not locally static (LRM 9.4.2), and neither
    /// is a primary that reads it.
    pub(super) global_subtypes: Vec<bool>,
    /// The state of the interpreter: frames, limits, caches.
    pub(super) run: super::interp::Run,
    /// Set while computing only the index ranges of an array type or
    /// subtype for display: an element subtype that cannot be evaluated is
    /// left opaque instead of stopping.
    pub(super) shape: bool,
    /// The budget of the elaboration that the evaluator works for.
    pub(super) meter: Option<Rc<super::env::Meter>>,
    /// The instances of generic packages and subprograms met, and the one
    /// the code being evaluated belongs to.
    pub(crate) inst: super::instance::Scopes,
    /// The external names met while evaluating, by arena, each with the
    /// place it was met at, for elaboration to bind (LRM 8.7).
    pub(super) externals: Vec<(Arena, ExprId, u32)>,
    /// Those met in the homes of passed package instances.
    pub(super) home_names: Vec<super::env::HomeName>,
    /// For the evaluator of a home, the elaboration its calls are part of.
    pub(super) lent: Option<super::env::Lent>,
    /// The place in the order of elaboration that elaboration gives what
    /// is evaluated next: the generic or port of a header being elaborated,
    /// or 0.
    pub(crate) place: u32,
    /// The aliases of external names that elaboration watches, shared by
    /// the evaluators of one query, and the reads of them met: the alias,
    /// the name that reads it, and the place.
    pub(super) watch: Option<Rc<std::cell::RefCell<crate::base::FastSet<DeclKey>>>>,
    pub(super) alias_reads: Vec<(DeclKey, Arena, ExprId, u32)>,
    /// While library packages are elaborated, the progress of their
    /// elaboration (LRM 14.2).
    pub(super) library: Option<Rc<super::env::Library>>,
    /// The declarations of this arena elaboration evaluated: while library
    /// packages are elaborated, since the last mark, so that an evaluation
    /// that waits for another part can be undone; in a block, since a
    /// package instance was last elaborated.
    pub(super) journal: Vec<u32>,
    /// How many declarations of this arena are being evaluated, each read by
    /// the one before it (`direct/ahead.rs`).
    declaring: u32,
    /// What the declarations evaluated ahead reported, until they are read.
    ahead: ahead::Ahead,
    /// The design unit whose arenas the evaluator reads one declaration at
    /// a time: that of an instantiation in a subprogram, which the
    /// evaluation of the arena that declares the subprogram may call.
    pub(super) apart: Option<crate::index::UnitSource>,
    /// The declaration last asked for, when its value was given up because
    /// it closes a cycle of library parts, until the read is reported.
    pub(super) early: Option<DeclKey>,
    /// Values of left operands of declared operators on a chain, computed
    /// before the call that reads them (`direct/chain.rs`), by arena and
    /// expression.
    pub(super) given: Vec<(Arena, ExprId, R<Value>)>,
    /// For the checks of statements, which read the declarations that wait
    /// for a conditional elaboration as if elaborated (`stmts.rs`).
    pub(super) open: Option<Box<super::stmts::Open<'a>>>,
    /// The instance of the subprogram body the evaluator is of, for the
    /// design stage, which names types and declarations as it has them.
    pub(crate) seen: Option<Rc<ty::Subst<'a>>>,
    /// Whether an attribute of an object alias has the value that the subtype
    /// of the alias gives, as in the body of a call the design stage lowers.
    pub(crate) views: bool,
    /// Whether a package bound in the environment has a home, and the
    /// evaluators of the homes that calls ran in.
    pub(super) homes_bound: bool,
    pub(super) homes: Vec<(Arc<super::home::Home>, Box<Ev<'a>>)>,
}

fn arena_parts(db: &dyn Db, arena: Arena) -> Src {
    match arena {
        Arena::Unit(u) => Src::Unit(hir::decl_exprs(db, u), hir::item_tree(db, u)),
        Arena::Body(b) => Src::Body(hir::body(db, b)),
    }
}

impl<'a> Ev<'a> {
    fn base(db: &'a dyn Db, project: Project, arena: Arena, own: Own) -> Self {
        Self::with_cx(db, project, Rc::new(Cx::new(db, project, arena)), own)
    }

    /// An evaluator over the arena of `cx`, a context built before.
    pub(super) fn with_cx(db: &'a dyn Db, project: Project, cx: Rc<Cx>, own: Own) -> Self {
        let arena = cx.arena;
        // One that reads values computed before computes none.
        let conditional = match &own {
            Own::Done(_) => Vec::new(),
            Own::Lazy(_) => conditional(db, arena, cx.src.tree()),
        };
        let mut cxs = FastMap::default();
        cxs.insert(arena, cx.clone());
        Self {
            db,
            project,
            root: arena,
            root_cx: cx.clone(),
            cx,
            cxs,
            lang: ty::lang_items_query(db, project),
            own,
            env: None,
            types: FastMap::default(),
            recent: Vec::new(),
            ops: FastMap::default(),
            issues: Vec::new(),
            effects: Vec::new(),
            global: false,
            conditional,
            global_subtypes: Vec::new(),
            run: super::interp::Run::default(),
            meter: None,
            shape: false,
            inst: super::instance::Scopes::default(),
            shared: None,
            externals: Vec::new(),
            home_names: Vec::new(),
            lent: None,
            place: 0,
            watch: None,
            alias_reads: Vec::new(),
            library: None,
            journal: Vec::new(),
            declaring: 0,
            ahead: ahead::Ahead::default(),
            apart: None,
            early: None,
            given: Vec::new(),
            open: None,
            seen: None,
            views: false,
            homes_bound: false,
            homes: Vec::new(),
        }
    }

    pub(super) fn root_arena(&self) -> Arena {
        self.root
    }

    /// Replace the environment of an instance being elaborated. What was
    /// learnt of types under the previous one is forgotten.
    pub(super) fn replace_env(&mut self, env: Option<Rc<super::env::Env>>) {
        self.library = env.as_ref().and_then(|e| e.library());
        // What a call runs may belong to an instance the environment binds.
        if self.inst.rebind() {
            self.run.rebind();
        }
        self.homes_bound = env.as_ref().is_some_and(|e| e.has_homes());
        self.env = env;
        self.types.clear();
        self.recent.clear();
        // Each block elaborates its own declarations (LRM 14.5.3).
        self.run.forget();
    }

    /// The context of `arena`, built once per evaluator.
    pub(super) fn cx_of(&mut self, arena: Arena) -> Rc<Cx> {
        if let Some(c) = self.cxs.get(&arena) {
            return c.clone();
        }
        let c = Rc::new(Cx::new(self.db, self.project, arena));
        self.cxs.insert(arena, c.clone());
        c
    }

    /// Evaluate `f` with the expressions of `arena`.
    pub(super) fn within<T>(&mut self, arena: Arena, f: impl FnOnce(&mut Self) -> T) -> T {
        if self.cx.arena == arena {
            return f(self);
        }
        let cx = self.cx_of(arena);
        let saved = std::mem::replace(&mut self.cx, cx);
        let r = f(self);
        self.cx = saved;
        r
    }

    /// Evaluate `f` with the expressions of `arena`.
    pub(crate) fn in_arena<T>(&mut self, arena: Arena, f: impl FnOnce(&mut Self) -> T) -> T {
        self.within(arena, f)
    }

    /// An evaluator that computes the arena's declarations on demand.
    pub(super) fn lazy(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        let n = arena_parts(db, arena).tree().decls.len();
        let mut ev = Self::base(db, project, arena, Own::Lazy(vec![Slot::Todo; n]));
        ev.global_subtypes = vec![false; n];
        ev
    }

    /// An evaluator over an arena whose declarations are evaluated.
    pub(crate) fn reading(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        values: Arc<ArenaValues>,
    ) -> Self {
        Self::base(db, project, arena, Own::Done(values))
    }

    pub(super) fn decl_count(&self) -> usize {
        self.root_cx.src.tree().decls.len()
    }

    pub(crate) fn tree_decl(&self, d: DeclId) -> &hir::Decl {
        self.cx.src.tree().decl(d)
    }

    pub(crate) fn decl_data(&self, d: DeclId) -> Option<DeclData> {
        self.cx.src.data(d).cloned()
    }

    pub(super) fn expr(&self, e: ExprId) -> Expr {
        self.cx.src.expr(e).clone()
    }

    /// Whether typing reported `e`, or left it undecided for a reason other
    /// than an attribute it does not type.
    pub(super) fn reported_or_undecided(&self, e: ExprId) -> bool {
        !matches!(
            self.cx.infer.fact(e),
            None | Some(Fact::None | Fact::Deferred(Deferral::Attribute))
        )
    }

    /// Whether `e` names an object as a whole and has no type because it is
    /// the prefix of an attribute whose value does not depend on that of the
    /// prefix.
    pub(crate) fn is_untyped_object(&self, e: ExprId) -> bool {
        self.fact(e).is_none()
            && !self.reported_or_undecided(e)
            && self.decl_of(e).is_some_and(|k| {
                matches!(
                    crate::infer::decl_denotes(self.db, self.project, &k),
                    crate::infer::Denotes::Object(_)
                )
            })
    }

    pub(super) fn fact(&self, e: ExprId) -> Option<&Typed> {
        match self.cx.infer.fact(e) {
            Some(Fact::Typed(t)) => Some(t),
            _ => None,
        }
    }

    /// Whether typing reported `e` as not static enough for its place:
    /// it is then left unevaluated, without a diagnostic of its own.
    fn rejected(&self, e: ExprId) -> R<()> {
        if !self.cx.not_static().is_empty() && self.cx.not_static().contains(&e) {
            return Err(Stop::NotStatic(Why::Typing));
        }
        Ok(())
    }

    /// How typing took expression `e`, borrowed.
    pub(super) fn via_ref(&self, e: ExprId) -> Option<&Via> {
        self.fact(e).map(|t| &t.via)
    }

    /// The declaration name `e` denotes, borrowed.
    pub(super) fn name_ref(&self, e: ExprId) -> Option<&DeclKey> {
        match self.cx.res_of(e) {
            Some(Res::Def(Def::Decl(k))) => Some(k),
            _ => None,
        }
    }

    /// The declaration of the evaluator's own arena that `key` names.
    pub(super) fn root_table_find(&self, key: &DeclKey) -> Option<DeclId> {
        self.root_cx.table.find(key)
    }

    pub(super) fn untyped(&self, e: ExprId) -> Stop {
        match self.cx.infer.fact(e) {
            Some(Fact::Error) => Stop::Failed,
            _ => Stop::NotStatic(Why::Typing),
        }
    }

    /// Report `f` at `e`. While a call is interpreted, the report is
    /// placed at the call in the declaration being evaluated, with a note
    /// at `e` in the body where evaluation failed.
    pub(super) fn fail<T>(&mut self, e: ExprId, f: Fault) -> R<T> {
        self.report(Some(super::Loc::Expr(e)), f, super::Severity::Error);
        Err(Stop::Failed)
    }

    /// A report that leaves the value computed and the design legal; inside
    /// an interpreted call it is placed at the call, as other reports are.
    fn warn(&mut self, e: ExprId, code: &'static str, message: impl Into<String>) {
        self.report(
            Some(super::Loc::Expr(e)),
            Fault::new(code, message),
            Severity::Warning,
        );
    }

    /// Report `f` at `at`, or at the call under way with a note at `at`.
    /// A report without a place outside a call is placed at no expression.
    pub(super) fn report(&mut self, at: Option<super::Loc>, f: Fault, severity: super::Severity) {
        // The actuals of the outermost call are evaluated before its frame
        // exists: their failures are their own. The defaults of its
        // parameters are evaluated where the subprogram is declared, in
        // another arena: their reports belong at the call.
        let foreign = self.cx.arena != self.root_arena();
        let site = self
            .run
            .site
            .as_ref()
            .filter(|_| !self.run.frames.is_empty() || foreign);
        // An expression is reported in the arena being evaluated only when
        // it belongs to that arena, or the report would name an unrelated
        // place.
        debug_assert!(
            site.is_some() || !foreign || at.is_none(),
            "{}: report at an expression of another arena outside any call",
            f.code
        );
        let issue = match site {
            None => Issue {
                code: f.code,
                expr: match at {
                    Some(super::Loc::Expr(e)) => e,
                    _ => ExprId(u32::MAX),
                },
                message: f.message,
                severity,
                related: None,
            },
            Some(site) => Issue {
                code: f.code,
                expr: site.expr,
                message: format!("{}, in the call of {}", f.message, site.callee),
                severity,
                related: at.map(|l| (self.cx.arena, l)),
            },
        };
        // A warning in a loop or a body called many times is said once.
        if self
            .issues
            .iter()
            .any(|i| i.code == issue.code && i.expr == issue.expr && i.message == issue.message)
        {
            return;
        }
        self.issues.push(issue);
    }

    pub(super) fn at<T>(&mut self, e: ExprId, r: ops::Out<T>) -> R<T> {
        match r {
            Ok(v) => Ok(v),
            Err(f) => self.fail(e, f),
        }
    }

    /// Note that name `e` reads `k`, when `k` is an alias of an external
    /// name that elaboration watches.
    pub(super) fn note_alias(&mut self, k: &DeclKey, e: ExprId) {
        if let Some(w) = &self.watch
            && !w.borrow().is_empty()
            && w.borrow().contains(k)
        {
            self.alias_reads
                .push((k.clone(), self.cx.arena, e, self.place));
        }
    }

    pub(super) fn decl_of(&self, e: ExprId) -> Option<DeclKey> {
        match self.cx.res_of(e) {
            Some(Res::Def(Def::Decl(k))) => Some(k.clone()),
            _ => None,
        }
    }

    // ---------------------------------------------------------------
    // Declarations

    /// The evaluated declaration of `key`: an object or subtype of a body
    /// being interpreted, a declaration of this arena, or one of another.
    pub(super) fn decl_val(&mut self, key: &DeclKey) -> DeclVal {
        if let Some(v) = self.env.as_ref().and_then(|e| e.decl(key)) {
            return v.clone();
        }
        let Some(library) = self.library.clone() else {
            return self.decl_val_here(key);
        };
        library.accesses.set(library.accesses.get() + 1);
        if let Some(v) = library.live.borrow().get(key) {
            return v.clone();
        }
        let v = self.decl_val_here(key);
        // While library packages are elaborated, a value only the
        // elaboration of another part gives makes that part needed (LRM
        // 14.2), as does one static evaluation could not give, as on a
        // cycle of the units; the access fails when it closes a cycle.
        if super::left_to_elaboration(&v)
            && let Some(u) = library_unit(key)
        {
            let why = match library.access(
                u,
                super::env::NeedKind::Decl,
                super::env::Target::Decl(key.clone()),
            ) {
                // An instance elaborated for a declaration of the part reads
                // one of the part that comes no earlier.
                super::env::Access::Free
                    if self.root_arena().unit() != u && library.unfinished(u, key) =>
                {
                    library.reports.set(library.reports.get() + 1);
                    self.early = Some(key.clone());
                    Why::Order
                }
                super::env::Access::Free => return v,
                // It lacks the value the part gives.
                super::env::Access::Need => {
                    self.lack();
                    Why::Need
                }
                super::env::Access::Report => {
                    self.early = Some(key.clone());
                    Why::Order
                }
            };
            let stop = Stop::NotStatic(why);
            return match v {
                DeclVal::Constant(_) => DeclVal::Constant(Err(stop)),
                DeclVal::Subtype(_) => DeclVal::Subtype(Err(stop)),
                DeclVal::Object(_) => DeclVal::Object(Err(stop)),
                DeclVal::Unit(_) => DeclVal::Unit(Err(stop)),
                _ => DeclVal::Deferred(why),
            };
        }
        v
    }

    /// [`Self::decl_val`] for the name at `e`, where a read that has no
    /// value because it closes a cycle of library parts is reported.
    pub(super) fn decl_val_at(&mut self, key: &DeclKey, e: ExprId) -> DeclVal {
        let v = self.decl_val(key);
        self.early_read(e);
        v
    }

    /// Report the read at `e` that closes a cycle of library parts, if the
    /// last value asked for is one: the declaration read is elaborated
    /// after the one that reads it in every order of the packages, or the
    /// other way round for another read of the cycle (LRM 14.2, 14.4.2.1),
    /// so the object read has no defined value (LRM 14.4.1).
    #[inline]
    pub(super) fn early_read(&mut self, e: ExprId) {
        if let Some(k) = self.early.take() {
            self.early_declaration(&k, e);
        }
    }

    #[cold]
    fn early_declaration(&mut self, k: &DeclKey, e: ExprId) {
        // The text leaves the result of an early read of a deferred constant
        // undefined and asks for the value of any other object (LRM 4.8).
        let deferred = matches!(
            ty::decl_kind(self.db, k),
            Some(DeclKind::Constant { deferred: true })
        );
        let instance = k.instance.as_ref().and_then(|i| instance_name(self.db, i));
        let message = if let Some(instance) = instance {
            format!(
                "{} of the package instance {instance} is read by an evaluation that gives it its \
                 value or waits for it, so the read has no value (LRM 14.2, 14.4.1, 14.4.2.1)",
                k.name
            )
        } else if k.arena == self.root_arena() {
            format!(
                "{} is read by the evaluation of its own declaration, so the read has no value \
                 (LRM 14.4.1, 14.4.2.1)",
                k.name
            )
        } else {
            let package = crate::resolve::unit_id(self.db, k.arena.unit())
                .map_or_else(|| "?".to_string(), |id| id.primary.to_string());
            format!(
                "{} is read before its declaration, in package {package}, is elaborated: the \
                 elaboration of that package waits, before it reaches the declaration, for the \
                 part that reads it, so the parts wait for each other and the read has no value \
                 (LRM 14.2, 14.4.1, 14.4.2.1)",
                k.name
            )
        };
        let (code, severity) = if deferred {
            (code::DEFERRED_EARLY, super::Severity::Warning)
        } else {
            (crate::base::strict::EARLY_READ, super::Severity::Error)
        };
        self.report(
            Some(super::Loc::Expr(e)),
            Fault::new(code, message),
            severity,
        );
    }

    /// The value of declaration `key` apart from the environment and the
    /// values of library packages elaborated so far.
    fn decl_val_here(&mut self, key: &DeclKey) -> DeclVal {
        // A declaration of an instance, or of the uninstantiated unit of
        // the instance the code being evaluated belongs to (LRM 4.4, 4.9).
        if key.instance.is_some() || self.inst.cur != 0 {
            if key.instance.is_none()
                && !self.run.frames.is_empty()
                && let Some(v) = self.frame_decl(key)
            {
                return v;
            }
            if let Some((s, k)) = self.scoped(key) {
                return self.instance_decl(s, &k);
            }
            if key.instance.is_some() {
                return DeclVal::Deferred(self.unfollowed(key));
            }
        }
        if !self.run.frames.is_empty()
            && let Some(v) = self.frame_decl(key)
        {
            return v;
        }
        if key.arena == self.root {
            let Some(d) = self.root_cx.table.find(key) else {
                return DeclVal::Deferred(Why::Typing);
            };
            let v = self.own_decl(d);
            let global = match &self.own {
                Own::Done(values) => values.global_subtypes.get(d.0 as usize),
                Own::Lazy(_) => self.global_subtypes.get(d.0 as usize),
            };
            if global == Some(&true) {
                self.global = true;
            }
            // A deferred constant of a package declared in this arena, or
            // read in the package body that completes it, during the
            // elaboration of a block (LRM 4.8).
            if matches!(v, DeclVal::Deferred(Why::DeferredConstant))
                && self.env.is_some()
                && self.library.is_none()
                && let Some((body, full)) =
                    super::deferred_full_query(self.db, self.project, key.clone())
                && body == self.root
            {
                return self.own_decl(full);
            }
            return v;
        }
        if self.apart == Some(key.arena.unit()) {
            return super::decl_alone_query(self.db, self.project, key.clone());
        }
        let values = super::arena_values(self.db, self.project, key.arena);
        let (file, ast, k) = crate::infer::split(key.arena);
        let table = table_query(self.db, file, ast, k);
        match table.find(key) {
            Some(d) => {
                if values.global_subtypes.get(d.0 as usize) == Some(&true) {
                    self.global = true;
                }
                let v = values
                    .decls
                    .get(d.0 as usize)
                    .cloned()
                    .unwrap_or(DeclVal::Deferred(Why::Parts));
                let v = self.opened_decl(key, d, v);
                // During elaboration a deferred constant of a library
                // package has the value of its full declaration, which the
                // package body elaborated before any block that uses the
                // package (LRM 4.8, 14.2). That holds as well where typing
                // gave the deferred constant no value, as when the units
                // of the package depend on it through a package body.
                if matches!(
                    v,
                    DeclVal::Deferred(Why::DeferredConstant | Why::Typing | Why::Parts)
                ) && self.env.is_some()
                    && let Some((body, full)) =
                        super::deferred_full_query(self.db, self.project, key.clone())
                {
                    let values = super::arena_values(self.db, self.project, body);
                    if values.global_subtypes.get(full.0 as usize) == Some(&true) {
                        self.global = true;
                    }
                    return values.decls.get(full.0 as usize).cloned().unwrap_or(v);
                }
                v
            }
            None => DeclVal::Deferred(Why::Typing),
        }
    }

    /// After `stop` ended the evaluation of an operand, the operands
    /// `rest` beside it, which would be evaluated whatever its value: while
    /// the declaration being elaborated waits for library parts, they are
    /// evaluated too, to find every part it needs in one evaluation. One
    /// that stops for another reason than a need may decide what follows,
    /// so the evaluation goes on past no further statement.
    pub(super) fn probe_rest(
        &mut self,
        stop: Stop,
        rest: impl IntoIterator<Item = ExprId>,
    ) -> Stop {
        if let Some(library) = self.library.clone()
            && library.probing()
        {
            for x in rest {
                if let Err(s) = self.expr_in(x, None)
                    && s != Stop::NotStatic(Why::Need)
                {
                    library.halted.set(true);
                }
            }
        }
        stop
    }

    /// Where the evaluation of the next declaration starts, for
    /// [`Self::rollback`] to undo it.
    pub(crate) fn checkpoint(&mut self) -> Mark {
        self.journal.clear();
        Mark {
            issues: self.issues.len(),
            effects: self.effects.len(),
            externals: self.externals.len(),
            home_names: self.home_names.len(),
            alias_reads: self.alias_reads.len(),
        }
    }

    /// Undo what was evaluated since `mark`, as for a declaration of a
    /// library package that waits for another part to be elaborated
    /// first: the declarations evaluated are evaluated again, and what was
    /// learnt meanwhile of types, parameters and designated subtypes, which
    /// may have read values that part gives, is forgotten.
    pub(crate) fn rollback(&mut self, mark: Mark) {
        self.issues.truncate(mark.issues);
        self.effects.truncate(mark.effects);
        self.externals.truncate(mark.externals);
        self.home_names.truncate(mark.home_names);
        self.alias_reads.truncate(mark.alias_reads);
        for d in self.journal.drain(..) {
            let i = d as usize;
            if let Own::Lazy(slots) = &mut self.own {
                slots[i] = Slot::Todo;
            }
            if let Some(g) = self.global_subtypes.get_mut(i) {
                *g = false;
            }
        }
        self.types.clear();
        self.recent.clear();
        self.inst.types.clear();
        self.run.forget();
        // An instance of a library read meanwhile has more values once what
        // the declaration waits for is elaborated.
        if self.inst.rebind() {
            self.run.rebind();
        }
    }

    /// The declaration `d` of this arena, read by its own evaluation. When a
    /// subprogram it calls leads to the read, in its body or by way of
    /// another declaration, the read is before `d` has its value (LRM
    /// 14.4.1, 14.4.2.1) and is reported; a declaration that depends on
    /// itself otherwise is an error reported where its names are resolved,
    /// or a type its own access type designates.
    #[cold]
    fn own_unfinished(&mut self, d: DeclId) -> DeclVal {
        if self.run.called_by(d)
            && let Some(k) = self.root_cx.table.key(d)
        {
            self.early = Some(k.clone());
            if let Some(library) = &self.library {
                library.reports.set(library.reports.get() + 1);
            }
            return DeclVal::Deferred(Why::Order);
        }
        DeclVal::Deferred(Why::Cycle)
    }

    /// The evaluated declaration `d` of this arena.
    pub(super) fn own_decl(&mut self, d: DeclId) -> DeclVal {
        let i = d.0 as usize;
        if self.declaring >= ahead::DEEP
            && matches!(&self.own, Own::Lazy(s) if matches!(s.get(i), Some(Slot::Todo)))
        {
            self.ahead(d);
        }
        match &mut self.own {
            Own::Done(v) => return v.decls.get(i).cloned().unwrap_or(DeclVal::None),
            Own::Lazy(slots) => match slots.get(i) {
                Some(Slot::Done(v)) => {
                    let v = v.clone();
                    self.read_ahead(d);
                    return v;
                }
                Some(Slot::Shared) => {
                    return self
                        .shared
                        .as_ref()
                        .and_then(|v| v.decls.get(i).cloned())
                        .unwrap_or(DeclVal::None);
                }
                Some(Slot::Busy) => return self.own_unfinished(d),
                Some(Slot::Todo) => slots[i] = Slot::Busy,
                None => return DeclVal::None,
            },
        }
        let outer = std::mem::replace(&mut self.global, false);
        // A declaration is evaluated in its own context, also when an
        // interpreted call reads it first: its errors are its own.
        let cx = std::mem::replace(&mut self.cx, self.root_cx.clone());
        let scope = std::mem::replace(&mut self.inst.cur, self.inst.root);
        // The steps of a call that reads it are counted before its own are, and
        // the call goes on with what it leaves of the budget.
        let calling = self.meter.is_some() && self.run.site.is_some();
        if calling {
            self.pause_budget();
        }
        let run = self.run.enter_decl(d);
        let apart = self.set_apart(d);
        let failures = self.issues.len();
        self.declaring += 1;
        let v = kept(self.compute_decl(d));
        self.declaring -= 1;
        // A read without a name of its own, as of the type of a value, is
        // reported at the declaration.
        if let Some(k) = self.early.take() {
            let at = match self.cx.src.data(d) {
                Some(DeclData::Object { init: Some(e), .. })
                | Some(DeclData::Object { subtype: e, .. })
                | Some(DeclData::Subtype(e)) => *e,
                _ => ExprId(u32::MAX),
            };
            self.early_declaration(&k, at);
        }
        if self.inst.outside.get(i) == Some(&true) || self.open.is_some() {
            self.issues.truncate(failures);
        }
        // What a declaration left unevaluated has no effect.
        let effects = std::mem::take(&mut self.run.store.io.effects);
        if !effects.is_empty() && !super::deferred(&v) {
            self.effects.push((d, effects.into()));
        }
        if let Some(outer) = apart {
            self.hold_back(d, outer);
        }
        if self.global
            && matches!(v, DeclVal::Subtype(Ok(_)))
            && let Some(g) = self.global_subtypes.get_mut(i)
        {
            *g = true;
        }
        self.run.leave_decl(run);
        if calling {
            self.resume_budget();
        }
        self.cx = cx;
        self.inst.cur = scope;
        self.global = outer;
        debug_assert!(!holds_object(&v), "a kept value holds an object: {v:?}");
        if let Own::Lazy(slots) = &mut self.own {
            slots[i] = Slot::Done(v.clone());
            if self.library.is_some() || self.env.is_some() && self.inst.root == 0 {
                self.journal.push(d.0);
            }
        }
        v
    }

    fn compute_decl(&mut self, d: DeclId) -> DeclVal {
        let decl = self.cx.src.tree().decl(d).clone();
        let data = self.cx.src.data(d).cloned().unwrap_or_default();
        if let Some(w) = self.conditional.get(d.0 as usize).copied().flatten() {
            // Left to the elaboration that may never happen; see
            // [`conditional`].
            let stop = Stop::NotStatic(w);
            return match (&decl.kind, &data) {
                (DeclKind::Constant { deferred: true }, _) => {
                    DeclVal::Deferred(Why::DeferredConstant)
                }
                (DeclKind::Constant { .. }, DeclData::Object { init: Some(_), .. }) => {
                    DeclVal::Constant(Err(stop))
                }
                (DeclKind::Type(hir::TypeKind::ProtectedBody | hir::TypeKind::Incomplete), _) => {
                    DeclVal::None
                }
                (DeclKind::Subtype | DeclKind::Type(_), _) => DeclVal::Subtype(Err(stop)),
                (DeclKind::PhysicalUnit { .. }, _) => DeclVal::Unit(Err(stop)),
                (
                    DeclKind::Signal(_)
                    | DeclKind::Variable { .. }
                    | DeclKind::InterfaceObject { .. }
                    | DeclKind::Constant { .. },
                    DeclData::Object { .. },
                ) => DeclVal::Object(Err(stop)),
                _ => DeclVal::None,
            };
        }
        match (&decl.kind, &data) {
            (DeclKind::Constant { deferred: true }, _) => DeclVal::Deferred(Why::DeferredConstant),
            (
                DeclKind::Constant { deferred: false },
                DeclData::Object {
                    subtype,
                    init: Some(init),
                },
            ) => DeclVal::Constant(self.constant(*subtype, *init)),
            (DeclKind::Subtype, DeclData::Subtype(e)) => {
                DeclVal::Subtype(self.indication(*e).map(|s| named(s, decl.name.clone())))
            }
            (DeclKind::Type(hir::TypeKind::ProtectedBody | hir::TypeKind::Incomplete), _) => {
                DeclVal::None
            }
            (DeclKind::Type(_), DeclData::Type(def)) => {
                let key = self.cx.table.key(d).cloned();
                match key {
                    Some(k) => DeclVal::Subtype(
                        self.type_decl(&k, def, d)
                            .map(|s| named(s, decl.name.clone())),
                    ),
                    None => DeclVal::None,
                }
            }
            (DeclKind::PhysicalUnit { primary: true }, _) => DeclVal::Unit(Ok(1)),
            (DeclKind::PhysicalUnit { primary: false }, DeclData::Unit(e)) => {
                DeclVal::Unit(self.unit_value(*e))
            }
            (
                DeclKind::Alias { .. },
                DeclData::Alias {
                    subtype, target, ..
                },
            ) => {
                let object = self.cx.table.key(d).is_some_and(|k| {
                    matches!(
                        ty::decl_type(self.db, self.project, k),
                        DeclTy::Alias(ty::AliasTy::Object(_))
                    )
                });
                if object {
                    let value = self.alias_value(*subtype, *target);
                    // Static evaluation has a check of its own
                    // ([`super::alias_issues`]).
                    if let Some(s) = subtype
                        && (self.env.is_some() || self.inst.root != 0)
                    {
                        let view = match &value {
                            Ok(c) => Some(c.sub.clone()),
                            Err(_) => self.quiet_indication(*s),
                        };
                        if let Some(view) = view {
                            self.elaborated_alias(*s, &view, *target);
                        }
                    }
                    // An alias of a signal or variable is no constant.
                    match value {
                        // The generic map of an instance gives an alias of a
                        // constant its value.
                        Err(Stop::NotStatic(Why::Generic)) if self.constant_root(*target) => {
                            DeclVal::Constant(Err(Stop::NotStatic(Why::Generic)))
                        }
                        Err(Stop::NotStatic(Why::Object | Why::Generic | Why::Subprogram)) => {
                            DeclVal::None
                        }
                        c => DeclVal::Constant(c),
                    }
                } else {
                    DeclVal::None
                }
            }
            (
                DeclKind::Signal(_)
                | DeclKind::Variable { .. }
                | DeclKind::InterfaceObject { .. }
                | DeclKind::Constant { .. },
                DeclData::Object { subtype, .. },
            ) => DeclVal::Object(self.indication(*subtype)),
            _ => DeclVal::None,
        }
    }

    fn constant(&mut self, subtype: ExprId, init: ExprId) -> R<Const> {
        let sub = self.indication(subtype)?;
        let v = self.expr_in(init, Some(&sub))?;
        let (value, sub) = self.convert_to(init, v, &sub)?;
        Ok(Const {
            value,
            sub,
            global: self.global,
        })
    }

    /// An object alias without a subtype indication denotes the value of
    /// its object (LRM 6.6.2); with one, the value seen through it.
    pub(super) fn alias_value(&mut self, subtype: Option<ExprId>, target: ExprId) -> R<Const> {
        let v = self.expr_in(target, None)?;
        let sub = match subtype {
            Some(s) => self.indication(s)?,
            None => match self.sub_of_expr(target)? {
                Some(s) => s,
                None => return Err(Stop::NotStatic(Why::Alias)),
            },
        };
        let (value, sub) = self.convert_to(target, v, &sub)?;
        Ok(Const {
            value,
            sub,
            global: self.global,
        })
    }

    /// The subtype of a constant name, for an alias of it.
    fn sub_of_expr(&mut self, e: ExprId) -> R<Option<Sub>> {
        match self.expr(e) {
            Expr::Name(_) | Expr::Selected { .. } => match self.decl_of(e) {
                Some(k) => match self.decl_val_at(&k, e) {
                    DeclVal::Constant(c) => Ok(Some(c?.sub)),
                    DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                    _ => Ok(None),
                },
                None => Ok(None),
            },
            // The view of the object an external constant name denotes
            // (LRM 8.7).
            Expr::External { .. } => self.object_sub(e, true),
            _ => Ok(None),
        }
    }

    /// The position number of a secondary physical unit (LRM 5.2.4.1).
    fn unit_value(&mut self, e: ExprId) -> R<i64> {
        match self.expr_in(e, None)? {
            Value::Int(i) => Ok(i),
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The first subtype of a type declaration.
    pub(super) fn type_decl(&mut self, key: &DeclKey, def: &HirTypeDef, d: DeclId) -> R<Sub> {
        let ty = Ty::Decl(key.clone());
        let td = match ty::decl_type(self.db, self.project, key) {
            DeclTy::Type(td) => td,
            _ => return Err(Stop::NotStatic(Why::Typing)),
        };
        match (&td.kind, def) {
            (TypeKind::Enumeration { literals }, _) => {
                let n = literals.len() as u32;
                Ok(Sub::of_scalar(Scalar {
                    name: None,
                    ty,
                    kind: Kind::Enum(n),
                    range: Range::ints(0, Dir::To, i64::from(n) - 1),
                }))
            }
            (TypeKind::Integer | TypeKind::Floating | TypeKind::Physical { .. }, _) => {
                let e = match def {
                    HirTypeDef::Range(e) | HirTypeDef::Physical(e) => *e,
                    _ => return Err(Stop::NotStatic(Why::Typing)),
                };
                let kind = match td.kind {
                    TypeKind::Integer => Kind::Int,
                    TypeKind::Floating => Kind::Real,
                    _ => Kind::Phys,
                };
                let (range, _) = self.range(e)?;
                // The bounds of an integer or physical type definition are
                // of some integer type, those of a floating type of some
                // floating type (LRM 5.2.3.1, 5.2.4.1, 5.2.5.1).
                let range = match (kind, range.left, range.right) {
                    (Kind::Real, Num::R(_), Num::R(_)) => range,
                    (Kind::Int | Kind::Phys, Num::I(_), Num::I(_)) => range,
                    _ => return Err(Stop::NotStatic(Why::Typing)),
                };
                Ok(Sub::of_scalar(Scalar {
                    name: None,
                    ty,
                    kind,
                    range,
                }))
            }
            (TypeKind::Array { .. }, HirTypeDef::Array { indices, element }) => {
                let mut index = Vec::new();
                let mut bounds = Vec::new();
                let mut constrained = true;
                for i in indices {
                    match i {
                        hir::Index::Unbounded(m) => {
                            constrained = false;
                            match self.mark(*m)? {
                                Sub::Scalar(s) => index.push(Arc::unwrap_or_clone(s)),
                                _ => return Err(Stop::NotStatic(Why::Typing)),
                            }
                        }
                        hir::Index::Constrained(r) => {
                            let s = self.discrete(*r)?;
                            bounds.push(s.range.bounds().ok_or(Stop::NotStatic(Why::Typing))?);
                            index.push(s);
                        }
                    }
                }
                let at = *element;
                let element = match self.indication(at) {
                    Err(Stop::NotStatic(_)) if self.shape => match &td.kind {
                        TypeKind::Array { element, .. } => Sub::opaque(element.base.clone()),
                        _ => return Err(Stop::NotStatic(Why::Typing)),
                    },
                    s => s?,
                };
                let levels = self.nested(at, &element)?;
                Ok(Sub::Array(Arc::new(ArraySub {
                    name: None,
                    ty,
                    index,
                    bounds: constrained.then_some(bounds),
                    element,
                    levels,
                })))
            }
            (TypeKind::Record { .. }, HirTypeDef::Record) => {
                // The element subtypes, in the order of the element
                // declarations (LRM 5.3.3).
                let tree = self.cx.src.tree();
                let entries: Vec<DeclId> = tree
                    .decl(d)
                    .region
                    .map(|r| {
                        tree.region(r)
                            .entries
                            .iter()
                            .filter_map(|e| match e.kind {
                                hir::EntryKind::Decl(f) => Some(f),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let mut fields = Vec::new();
                let mut levels = 1;
                for f in entries {
                    let decl = self.cx.src.tree().decl(f).clone();
                    let (DeclKind::Field, Some(name)) = (&decl.kind, decl.name) else {
                        continue;
                    };
                    let Some(DeclData::Object { subtype, .. }) = self.cx.src.data(f).cloned()
                    else {
                        return Err(Stop::NotStatic(Why::Typing));
                    };
                    let element = self.indication(subtype)?;
                    levels = levels.max(self.nested(subtype, &element)?);
                    fields.push((name, element));
                }
                Ok(Sub::Record(Arc::new(RecordSub {
                    name: None,
                    ty,
                    fields,
                    levels,
                })))
            }
            _ => Ok(Sub::opaque(ty)),
        }
    }

    /// How many levels deep a composite type with elements of the subtype
    /// `element`, written at `at`, nests. A type past the limit has no first
    /// subtype, and so none of those made of it have one: every walk over a
    /// subtype or value recurses at most as often as the limit says.
    fn nested(&mut self, at: ExprId, element: &Sub) -> R<u32> {
        let limit = self.project.max_nesting(self.db);
        let levels = element.levels().saturating_add(1);
        if levels > limit {
            return self.limit(
                at,
                format!(
                    "this type nests more than {limit} array and record types, so it and the \
                     types made of it have no value"
                ),
            );
        }
        Ok(levels)
    }

    // ---------------------------------------------------------------
    // Types and subtypes

    pub(super) fn info(&mut self, ty: &Ty) -> R<Arc<TypeInfo>> {
        let i = self.first_info(ty)?;
        // Each call elaborates the types of its subprogram (LRM 14.6), whose
        // ranges can be those of its parameters: what is kept of such a type
        // can be of another call.
        if let Ty::Decl(k) = ty
            && matches!(k.arena, Arena::Body(_))
            && !self.run.frames.is_empty()
            && let Some(of_call) = self.frame_decl(k)
        {
            let first = match of_call {
                DeclVal::Subtype(Ok(s)) => s,
                // Its own declaration is being elaborated.
                DeclVal::Deferred(Why::Order) => return Ok(i),
                _ => return Err(Stop::NotStatic(Why::Need)),
            };
            if i.first.as_ref() == Some(&first) {
                return Ok(i);
            }
            let base = match (i.kind, first.scalar()) {
                (Some(Kind::Int), Some(s)) => integer_base(s),
                _ => i.base,
            };
            return Ok(Arc::new(TypeInfo {
                base,
                first: Some(first),
                ..(*i).clone()
            }));
        }
        Ok(i)
    }

    /// What is known of the type `ty`: of one a subprogram declares, as the
    /// first call that asked had it.
    fn first_info(&mut self, ty: &Ty) -> R<Arc<TypeInfo>> {
        // A type of an instance's uninstantiated unit, as the instance has
        // it (LRM 4.9, 6.5.3).
        if let Ty::Decl(k) = ty
            && self.inst.depends_cur(k)
        {
            return self.scoped_info(ty);
        }
        // Types repeat in a loop: comparing with the few seen last is
        // cheaper than hashing the declaration key.
        // Names tell most types apart before their regions are compared.
        let same = |t: &Ty| match (t, ty) {
            (Ty::Decl(a), Ty::Decl(b)) => a.name == b.name && a == b,
            _ => t == ty,
        };
        if let Some((_, i)) = self.recent.iter().find(|(t, _)| same(t)) {
            return i.clone();
        }
        let i = match self.types.get(ty) {
            Some(i) => i.clone(),
            None => {
                let i = self.compute_info(ty).map(Arc::new);
                self.types.insert(ty.clone(), i.clone());
                i
            }
        };
        if self.recent.len() == 8 {
            drop(self.recent.remove(0));
        }
        self.recent.push((ty.clone(), i.clone()));
        i
    }

    fn compute_info(&mut self, ty: &Ty) -> R<TypeInfo> {
        let blank = |kind: Kind, base: (i64, i64), first: Option<Sub>| TypeInfo {
            def: None,
            kind: Some(kind),
            base,
            first,
            literals: Arc::default(),
            positions: HashMap::new(),
        };
        match ty {
            Ty::UniversalInteger => Ok(blank(
                Kind::Int,
                ops::I64,
                Some(Sub::of_scalar(Scalar {
                    name: None,
                    ty: Ty::UniversalInteger,
                    kind: Kind::Int,
                    range: Range::ints(i64::MIN, Dir::To, i64::MAX),
                })),
            )),
            Ty::UniversalReal => Ok(blank(
                Kind::Real,
                ops::I64,
                Some(Sub::of_scalar(Scalar {
                    name: None,
                    ty: Ty::UniversalReal,
                    kind: Kind::Real,
                    range: real_range(),
                })),
            )),
            Ty::Error => Err(Stop::Failed),
            Ty::Decl(k) => {
                // A generic type seen through an instance is the subtype
                // of its actual (LRM 6.5.3).
                if k.instance.is_some()
                    && let Some(r) = self.instance_type_info(k)
                {
                    return r.map(|i| (*i).clone());
                }
                let def =
                    ty::type_def(self.db, self.project, ty).ok_or(Stop::NotStatic(Why::Typing))?;
                let first = match self.decl_val(k) {
                    DeclVal::Subtype(s) => s?,
                    DeclVal::Deferred(w) => return Err(Stop::NotStatic(w)),
                    _ => return Err(Stop::NotStatic(Why::Typing)),
                };
                let (kind, base) = match (&def.kind, first.scalar()) {
                    (TypeKind::Enumeration { literals }, _) => (
                        Some(Kind::Enum(literals.len() as u32)),
                        (0, literals.len() as i64 - 1),
                    ),
                    (TypeKind::Integer, Some(s)) => (Some(Kind::Int), integer_base(s)),
                    (TypeKind::Physical { .. }, _) => (Some(Kind::Phys), ops::I64),
                    (TypeKind::Floating, _) => (Some(Kind::Real), ops::I64),
                    _ => (None, ops::I64),
                };
                let literals = match &def.kind {
                    TypeKind::Enumeration { literals } => literals.clone(),
                    _ => Arc::default(),
                };
                let positions = literals
                    .iter()
                    .enumerate()
                    .map(|(i, n)| (n.clone(), i as u32))
                    .collect();
                Ok(TypeInfo {
                    def: Some(def),
                    kind,
                    base,
                    first: Some(first),
                    literals,
                    positions,
                })
            }
        }
    }

    /// The scalar subtype that is the base type of `ty`: its whole range.
    fn base_sub(&mut self, ty: &Ty) -> R<Sub> {
        let info = self.info(ty)?;
        match (info.kind, &info.first) {
            (Some(Kind::Real), _) => Ok(Sub::of_scalar(Scalar {
                name: None,
                ty: ty.clone(),
                kind: Kind::Real,
                range: real_range(),
            })),
            (Some(k), _) => Ok(Sub::of_scalar(Scalar {
                name: None,
                ty: ty.clone(),
                kind: k,
                range: Range::ints(info.base.0, Dir::To, info.base.1),
            })),
            (None, Some(Sub::Array(a))) => Ok(Sub::Array(Arc::new(ArraySub {
                bounds: None,
                ..(**a).clone()
            }))),
            (None, Some(s)) => Ok(s.clone()),
            (None, None) => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// The subtype a type mark denotes.
    fn mark(&mut self, e: ExprId) -> R<Sub> {
        // `'BASE`, `'SUBTYPE`, `'ELEMENT` and parentheses are walked without
        // recursion, from the outermost attribute to the name they are of.
        // The base type of a base type is itself (LRM 5.1, 16.2.2), so of
        // several `'BASE` in a row one is kept.
        let mut at = e;
        let mut chain: Vec<SubtypeOf> = Vec::new();
        loop {
            self.rejected(at)?;
            match self.expr(at) {
                Expr::Attribute {
                    prefix,
                    designator: Some(d),
                    ..
                } if let Some(of) = SubtypeOf::named(d.as_str()) => {
                    if !(of == SubtypeOf::Base && chain.last() == Some(&of)) {
                        chain.push(of);
                    }
                    at = prefix;
                }
                Expr::Paren(x) => at = x,
                _ => break,
            }
        }
        // An object can be the prefix of `'SUBTYPE` and `'ELEMENT` alone.
        let object = matches!(chain.last(), Some(SubtypeOf::Object | SubtypeOf::Element))
            && !self.names_subtype(at);
        // `'SUBTYPE` is of an object, which no other of them denotes (LRM
        // 16.2.2): typing reported it.
        let objects = chain.iter().filter(|of| **of == SubtypeOf::Object).count();
        if objects > usize::from(object && chain.last() == Some(&SubtypeOf::Object)) {
            return Err(Stop::NotStatic(Why::Typing));
        }
        let mut s = if object {
            self.object_named(at)?
        } else {
            self.mark_named(at)?
        };
        let mut whole = false;
        for of in chain.iter().rev() {
            s = match (of, &s) {
                (SubtypeOf::Object, _) => s,
                (SubtypeOf::Base, _) => {
                    whole = true;
                    self.base_sub(&s.ty().clone())?
                }
                // The elements of the base type have no constraint, where they
                // are composite (LRM 5.3.2.1): this slice does not follow it.
                (SubtypeOf::Element, Sub::Array(a)) if !(whole && a.element.levels() > 0) => {
                    a.element.clone()
                }
                (SubtypeOf::Element, _) => return Err(Stop::NotStatic(Why::Attribute)),
            };
        }
        // What an attribute of an object denotes is fully constrained (LRM
        // 16.2.2, 16.2.3). A range that is not known here is one that an
        // actual or a value gives (LRM 5.3.2.2).
        if object && is_open(&s) {
            return Err(Stop::NotStatic(self.open_why(at)));
        }
        Ok(s)
    }

    /// The subtype of the object that the prefix `p` of `'SUBTYPE` or `'ELEMENT`
    /// names, with the index ranges a value or an actual gives it (LRM
    /// 5.3.2.2). In a type mark typing gives the parts of a name no type, so
    /// they are followed by their form. An index chooses none of the subtype,
    /// and is not evaluated.
    fn object_named(&mut self, p: ExprId) -> R<Sub> {
        let mut parts = Vec::new();
        let mut at = p;
        while self.fact(at).is_none() && self.decl_of(at).is_none() {
            at = match self.expr(at) {
                Expr::Selected {
                    prefix, all: false, ..
                }
                | Expr::Apply { prefix, .. } => {
                    parts.push(at);
                    prefix
                }
                Expr::Paren(x) => x,
                _ => break,
            };
        }
        // Only an object has elements and slices (LRM 8.3 to 8.5): those of a
        // type are an error, also where an attribute denotes it, as in
        // `o'subtype(1)'subtype`.
        let attribute = matches!(
            self.expr(at),
            Expr::Attribute { designator: Some(d), .. } if SubtypeOf::named(d.as_str()).is_some()
        );
        if !parts.is_empty() && (attribute || self.names_subtype(at)) {
            return Err(Stop::NotStatic(Why::Typing));
        }
        let mut s = self.whole_object(at)?;
        for x in parts.into_iter().rev() {
            s = match (self.expr(x), s) {
                (
                    Expr::Selected {
                        suffix: Some(n), ..
                    },
                    Sub::Record(r),
                ) => match r.field(&n) {
                    Some(i) => r.fields[i].1.clone(),
                    None => return Err(Stop::NotStatic(Why::Typing)),
                },
                // Whether it is an element or a slice, only the error could tell.
                (Expr::Apply { args, .. }, Sub::Array(_)) if self.names_untyped_subtype(&args) => {
                    return Err(Stop::NotStatic(Why::Typing));
                }
                // A slice has a range of its own, which is not evaluated.
                (Expr::Apply { args, .. }, Sub::Array(a)) if self.is_range(&args) => {
                    Sub::Array(Arc::new(ArraySub {
                        bounds: None,
                        ..(*a).clone()
                    }))
                }
                (Expr::Apply { args, .. }, Sub::Array(a)) if args.len() == a.index.len() => {
                    a.element.clone()
                }
                _ => return Err(Stop::NotStatic(Why::Attribute)),
            };
        }
        Ok(s)
    }

    /// The subtype of the object that `e`, no part of another, names. An
    /// object of an access type has that subtype, and not the one of what its
    /// value designates.
    fn whole_object(&mut self, e: ExprId) -> R<Sub> {
        let Some(k) = self.decl_of(e) else {
            return match self.fact(e).map(|t| &t.via) {
                Some(Via::Dereference) => self.prefix_sub(e),
                _ => self.prefix_sub_of(e),
            };
        };
        match self.decl_val(&k) {
            DeclVal::Constant(Ok(c)) => {
                self.note_alias(&k, e);
                self.global |= c.global;
                Ok(if is_open(&c.sub) {
                    super::interp::shape_of(&c.sub, &c.value)
                } else {
                    c.sub
                })
            }
            // An alias has the subtype it views its object with, which
            // elaboration gives.
            DeclVal::None
                if matches!(
                    ty::decl_type(self.db, self.project, &k),
                    DeclTy::Alias(ty::AliasTy::Object(_))
                ) =>
            {
                self.note_alias(&k, e);
                let view = self.env.as_ref().and_then(|env| env.alias(&k)).cloned();
                view.ok_or(Stop::NotStatic(Why::Attribute))
            }
            _ => self.prefix_sub_of(e),
        }
    }

    /// Whether the arguments of the name of an array are the discrete range of
    /// a slice: a range, or a subtype indication, which an attribute can give
    /// (LRM 5.3.2.1, 8.5).
    fn is_range(&mut self, args: &[Assoc]) -> bool {
        let [
            Assoc {
                actual: Actual::Expr(x),
                ..
            },
        ] = args
        else {
            return false;
        };
        match self.expr(*x) {
            Expr::Range { .. } | Expr::Subtype(_) => true,
            Expr::Attribute {
                designator: Some(d),
                ..
            } => matches!(
                d.as_str(),
                "range" | "reverse_range" | "subtype" | "element" | "base"
            ),
            Expr::Apply { prefix, .. } => matches!(
                self.expr(prefix),
                Expr::Attribute { designator: Some(d), .. }
                    if matches!(d.as_str(), "range" | "reverse_range")
            ),
            _ => self.names_subtype(*x),
        }
    }

    /// Whether the one argument of a name is that of a type or subtype with an
    /// error, or of an alias with one, which may be of a type.
    fn names_untyped_subtype(&mut self, args: &[Assoc]) -> bool {
        let [
            Assoc {
                actual: Actual::Expr(x),
                ..
            },
        ] = args
        else {
            return false;
        };
        self.decl_of(*x).is_some_and(|k| {
            matches!(ty::decl_type(self.db, self.project, &k), DeclTy::Untyped(_))
                && matches!(
                    ty::decl_kind(self.db, &k),
                    Some(
                        DeclKind::Type(_)
                            | DeclKind::Subtype
                            | DeclKind::Alias {
                                signature: false,
                                ..
                            }
                    )
                )
        })
    }

    /// Whether the name `e` denotes a type or subtype, and not an object.
    fn names_subtype(&mut self, e: ExprId) -> bool {
        self.decl_of(e).is_some_and(|k| {
            matches!(
                ty::decl_type(self.db, self.project, &k),
                DeclTy::Type(_) | DeclTy::Subtype(_) | DeclTy::Alias(ty::AliasTy::Type { .. })
            )
        })
    }

    /// Why an index range of the prefix `p` is not known: that of a generic
    /// or parameter of an unconstrained type waits for the actual.
    fn open_why(&self, p: ExprId) -> Why {
        match self.decl_of(p).map(|k| self.object_why(&k)) {
            Some(w @ (Why::Generic | Why::Subprogram)) => w,
            _ => Why::Attribute,
        }
    }

    /// [`Self::mark`] of a mark that is neither such an attribute nor
    /// parenthesised.
    fn mark_named(&mut self, e: ExprId) -> R<Sub> {
        match self.expr(e) {
            Expr::Name(_) | Expr::Selected { .. } => {
                let Some(k) = self.decl_of(e) else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let v = self.decl_val(&k);
                self.deferred_without_value(&k, &v, e);
                match v {
                    DeclVal::Subtype(s) => s,
                    DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                    _ => match ty::decl_type(self.db, self.project, &k) {
                        // An alias of a type or subtype denotes it.
                        DeclTy::Alias(ty::AliasTy::Type { subtype, .. }) => match subtype.mark {
                            Some(m) => match self.decl_val_at(&m, e) {
                                DeclVal::Subtype(s) => s,
                                _ => Err(Stop::NotStatic(Why::Alias)),
                            },
                            None => Err(Stop::NotStatic(Why::Alias)),
                        },
                        DeclTy::Type(td) if matches!(td.kind, TypeKind::Interface) => {
                            Err(Stop::NotStatic(Why::Generic))
                        }
                        _ => Err(Stop::NotStatic(Why::Typing)),
                    },
                }
            }
            Expr::Subtype(_) => self.indication(e),
            _ => Err(Stop::NotStatic(Why::Attribute)),
        }
    }

    /// The subtype a subtype indication denotes, with the compatibility of
    /// its constraint checked (LRM 5.2.1, 5.3.2.2, 14.4.2.4).
    pub(crate) fn indication(&mut self, e: ExprId) -> R<Sub> {
        self.rejected(e)?;
        match self.expr(e) {
            Expr::Subtype(ind) => {
                if let Some(c) = &ind.constraint {
                    self.fitting(ind.mark, c)?;
                }
                let base = self.type_mark(ind.mark)?;
                match &ind.constraint {
                    None => Ok(base),
                    Some(c) => self.constrain(base, c),
                }
            }
            Expr::Missing => Err(Stop::Failed),
            // A subtype indication written as a name, as the actual of a
            // generic type can be: `bit_vector(1 downto 0)`,
            // `t(open)(3 downto 0)`, `r(f(0 to 1))`.
            Expr::Apply { .. } => {
                // Groups that form no constraint were reported by typing
                // (DT0309) and denote no subtype.
                let Some(Ok((mark, c))) = crate::hir::applied_constraint(&|x| self.expr(x), e)
                else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                self.fitting(mark, &c)?;
                let base = self.type_mark(mark)?;
                self.constrain(base, &c)
            }
            _ => self.type_mark(e),
        }
    }

    /// The subtype the type mark `e` of a subtype indication denotes. Of an
    /// attribute that denotes a subtype the type stage reads `'ELEMENT` alone:
    /// any other mark of that form has no type, for an error in it or not. An
    /// expression in its place, such as a type mark in parentheses, denotes
    /// none either: typing reports it as the actual of a generic type.
    fn type_mark(&mut self, e: ExprId) -> R<Sub> {
        let mut at = e;
        while let Expr::Attribute {
            prefix,
            designator: Some(d),
            ..
        } = self.cx.src.expr(at)
        {
            if d.as_str() != "element"
                && matches!(
                    self.cx.src.expr(*prefix),
                    Expr::Attribute { designator: Some(p), .. }
                        if SubtypeOf::named(p.as_str()).is_some()
                )
            {
                return Err(Stop::NotStatic(Why::Typing));
            }
            at = *prefix;
        }
        if self.cx.src.expr(e).is_no_type_mark() || matches!(self.cx.src.expr(at), Expr::Paren(_)) {
            return Err(Stop::NotStatic(Why::Typing));
        }
        self.mark(e)
    }

    /// Refuse the constraint `c` of the type mark `mark` when typing
    /// reported it, or a range of it, as one that does not fit (DT0309):
    /// the subtype of every indication is evaluated here, so none whose
    /// constraint typing rejected is used.
    fn fitting(&self, mark: ExprId, c: &Constraint) -> R<()> {
        let bad = &self.cx.names.bad_constraints;
        if bad.is_empty() {
            return Ok(());
        }
        let mut hit = bad.contains(&mark);
        let mut stack = vec![(c, 0u32)];
        while let Some((c, depth)) = stack.pop()
            && !hit
        {
            if depth > 64 {
                break;
            }
            match c {
                Constraint::Range(r) => hit = bad.contains(r),
                Constraint::Array { index, element } => {
                    hit = index.iter().flatten().any(|r| bad.contains(r));
                    if let Some(el) = element {
                        stack.push((el, depth + 1));
                    }
                }
                Constraint::Record(list) => {
                    stack.extend(
                        list.iter()
                            .filter_map(|(_, c)| c.as_ref())
                            .map(|c| (c, depth + 1)),
                    );
                }
            }
        }
        if hit {
            return Err(Stop::NotStatic(Why::Typing));
        }
        Ok(())
    }

    pub(super) fn constrain(&mut self, base: Sub, c: &Constraint) -> R<Sub> {
        match (base, c) {
            (Sub::Scalar(s), Constraint::Range(r)) => {
                let (range, _) = self.range(*r)?;
                self.compatible(*r, &range, &s)?;
                Ok(Sub::of_scalar(Scalar {
                    name: None,
                    ty: s.ty.clone(),
                    kind: s.kind,
                    range,
                }))
            }
            (Sub::Array(a), Constraint::Array { index, element }) => {
                let mut a = (*a).clone();
                if let Some(list) = index {
                    if list.len() != a.index.len() {
                        return Err(Stop::NotStatic(Why::Typing));
                    }
                    let mut dims = Vec::new();
                    for (r, idx) in list.iter().zip(a.index.clone()) {
                        let s = self.discrete(*r)?;
                        self.compatible(*r, &s.range, &idx)?;
                        dims.push(s.range.bounds().ok_or(Stop::NotStatic(Why::Typing))?);
                    }
                    a.bounds = Some(dims);
                    a.name = None;
                }
                if let Some(el) = element {
                    a.element = match self.constrain(a.element.clone(), el) {
                        Err(Stop::NotStatic(_)) if self.shape => {
                            Sub::opaque(a.element.ty().clone())
                        }
                        s => s?,
                    };
                }
                Ok(Sub::Array(Arc::new(a)))
            }
            (Sub::Record(r), Constraint::Record(list)) => {
                // A record constraint constrains the named elements (LRM
                // 5.3.3).
                let mut r = (*r).clone();
                for (name, c) in list {
                    let (Some(name), Some(c)) = (name, c) else {
                        return Err(Stop::NotStatic(Why::Typing));
                    };
                    let i = r.field(name).ok_or(Stop::NotStatic(Why::Typing))?;
                    r.fields[i].1 = self.constrain(r.fields[i].1.clone(), c)?;
                }
                r.name = None;
                Ok(Sub::Record(Arc::new(r)))
            }
            (Sub::Other(o), c) => Ok(Sub::Other(self.constrain_access(o, c))),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// Check that `range` fits `s`: a null range always does, any other
    /// only with both bounds inside `s` (LRM 5.2.1).
    fn compatible(&mut self, at: ExprId, range: &Range, s: &Scalar) -> R<()> {
        if range.is_null() {
            return Ok(());
        }
        for b in [range.left, range.right] {
            if !s.range.contains(&b.value()) {
                let shown = self.show_num(b, &s.ty)?;
                let of = self.show_range(&s.range, &s.ty)?;
                return self.fail(
                    at,
                    Fault::new(
                        code::RANGE,
                        format!(
                            "bound {shown} is outside the range {of} of {}",
                            self.scalar_name(s)
                        ),
                    ),
                );
            }
        }
        Ok(())
    }

    /// A range: `L to R`, `L downto R`, a range attribute or a subtype;
    /// with the type of its bounds.
    pub(super) fn range(&mut self, e: ExprId) -> R<(Range, Ty)> {
        self.rejected(e)?;
        match self.expr(e) {
            Expr::Range {
                left,
                direction,
                right,
            } => {
                let l = self.expr_in(left, None)?;
                let r = self.expr_in(right, None)?;
                let ty = self
                    .fact(left)
                    .map(|t| t.ty.clone())
                    .ok_or(Stop::NotStatic(Why::Typing))?;
                let dir = match direction {
                    Direction::To => Dir::To,
                    Direction::Downto => Dir::Downto,
                };
                let (Some(left), Some(right)) = (Num::of(&l), Num::of(&r)) else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                Ok((Range { left, right, dir }, ty))
            }
            Expr::Paren(x) => self.range(x),
            Expr::Attribute {
                prefix,
                designator: Some(d),
                ..
            } if matches!(d.as_str(), "range" | "reverse_range") => {
                self.range_attr(prefix, d.as_str() == "reverse_range", 1)
            }
            Expr::Apply { prefix, args } => match self.expr(prefix) {
                Expr::Attribute {
                    prefix: p,
                    designator: Some(d),
                    ..
                } if matches!(d.as_str(), "range" | "reverse_range") => {
                    let n = self.dimension(&args)?;
                    self.range_attr(p, d.as_str() == "reverse_range", n)
                }
                _ => Err(Stop::NotStatic(Why::Unsupported)),
            },
            _ => {
                let s = self.indication(e)?;
                match s {
                    Sub::Scalar(s) => Ok((s.range, s.ty.clone())),
                    _ => Err(Stop::NotStatic(Why::Typing)),
                }
            }
        }
    }

    /// A discrete range as a scalar subtype of the type of its bounds.
    pub(super) fn discrete(&mut self, e: ExprId) -> R<Scalar> {
        let (range, ty) = self.range(e)?;
        // A discrete range whose bounds are universal is of type INTEGER
        // (LRM 5.3.2.2); typing has converted its bounds already.
        let info = self.info(&ty)?;
        let kind = info.kind.ok_or(Stop::NotStatic(Why::Typing))?;
        Ok(Scalar {
            name: None,
            ty,
            kind,
            range,
        })
    }

    fn range_attr(&mut self, prefix: ExprId, reverse: bool, n: usize) -> R<(Range, Ty)> {
        let a = self.prefix_array(prefix)?;
        let Some(b) = a.dims.get(n - 1).copied() else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let idx = a
            .index
            .get(n - 1)
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let b = if reverse {
            Bounds::new(b.right, flip(b.dir), b.left)
        } else {
            b
        };
        Ok((Range::ints(b.left, b.dir, b.right), idx.ty))
    }

    /// The dimension argument of an array attribute: a locally static
    /// universal integer, 1 when absent (LRM 16.2.3).
    fn dimension(&mut self, args: &[Assoc]) -> R<usize> {
        match args {
            [] => Ok(1),
            [
                Assoc {
                    formal: None,
                    actual: Actual::Expr(x),
                },
            ] => match self.expr_in(*x, None)? {
                Value::Int(n) if n >= 1 => Ok(n as usize),
                _ => Err(Stop::NotStatic(Why::Typing)),
            },
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    // ---------------------------------------------------------------
    // Expressions

    /// The value of an expression whose context requires `hint`, when the
    /// context gives a subtype.
    pub(crate) fn expr_in(&mut self, e: ExprId, hint: Option<&Sub>) -> R<Value> {
        if !self.given.is_empty()
            && let Some(v) = self.take_given(e)
        {
            return v;
        }
        if self.chained(e) {
            return self.chain_value(e);
        }
        self.rejected(e)?;
        if !self.run.frames.is_empty()
            && let Some(v) = self.ready(e)
        {
            return Ok(v);
        }
        // The typing and the expression are read through a handle of the
        // context, so neither is copied.
        let cx = self.cx.clone();
        let Some(Fact::Typed(t)) = cx.infer.fact(e) else {
            return Err(self.untyped(e));
        };
        let v = self.value(&cx, e, t, hint)?;
        // An implicitly converted universal operand (LRM 9.3.6) must be a
        // value of its target type.
        if t.universal.is_some() && t.universal.as_ref() != Some(&t.ty) {
            return self.implicit(e, v, &t.ty);
        }
        Ok(v)
    }

    fn implicit(&mut self, e: ExprId, v: Value, to: &Ty) -> R<Value> {
        let info = self.info(to)?;
        match (info.kind, &v) {
            (Some(Kind::Int), Value::Int(i)) => {
                let r = ops::fit(i128::from(*i), info.base, "the implicit conversion");
                self.at(e, r).map(Value::Int)
            }
            _ => Ok(v),
        }
    }

    fn value(&mut self, cx: &Cx, e: ExprId, t: &Typed, hint: Option<&Sub>) -> R<Value> {
        match cx.src.expr(e) {
            Expr::Paren(x) => self.expr_in(*x, hint),
            Expr::Literal(l) => self.literal(e, l, t, hint),
            Expr::Physical { value, unit } => self.physical(e, value, *unit, &t.ty),
            Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. }
                if matches!(
                    t.via,
                    Via::Index | Via::Slice | Via::Element(_) | Via::Dereference
                ) =>
            {
                let p = self.prefix_value(*prefix)?;
                self.part_of(cx, e, *prefix, t, p)
            }
            Expr::Name(_) | Expr::Selected { .. } => self.name(e, t),
            Expr::Unary { op, operand } => self.unary(e, *op, *operand, t),
            Expr::Binary { op, lhs, rhs } => self.binary(e, *op, *lhs, *rhs, t),
            Expr::Apply { prefix, args } => self.apply(e, *prefix, args, t, hint),
            Expr::Attribute { .. } => self.attribute(e, e, &[], t),
            Expr::Qualified { mark, operand } => {
                let sub = self.mark(*mark)?;
                let v = self.expr_in(*operand, Some(&sub))?;
                // A qualified expression converts its operand to the
                // subtype of its type mark (LRM 9.3.5).
                self.conform(*operand, v, &sub)
            }
            Expr::Aggregate(list) => self.aggregate(e, list, &t.ty, hint),
            Expr::Allocator(x) => self.allocator(e, *x, &t.ty),
            Expr::External { subtype, .. } => self.external_value(e, *subtype),
            Expr::Missing => Err(Stop::Failed),
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    fn literal(&mut self, e: ExprId, l: &Literal, t: &Typed, hint: Option<&Sub>) -> R<Value> {
        match l {
            Literal::Integer(n) => {
                let r = ops::fit(*n, ops::I64, "the literal");
                self.at(e, r).map(Value::Int)
            }
            Literal::Real(r) => Ok(Value::Real(Real::new(r.value()))),
            Literal::Char(_) => {
                let d = l.designator().ok_or(Stop::Failed)?;
                let info = self.info(&t.ty)?;
                match info.positions.get(&d) {
                    Some(p) => Ok(Value::Int(i64::from(*p))),
                    None => Err(Stop::Failed),
                }
            }
            Literal::String(s) | Literal::BitString(s) => self.string(&t.ty, s, hint),
            Literal::Null => Ok(Value::Access(None)),
            Literal::Error => Err(Stop::Failed),
        }
    }

    /// A string or bit string literal: a one-dimensional array of
    /// characters whose index range follows the rules of a positional
    /// aggregate (LRM 9.3.2, 9.3.3.3).
    fn string(&mut self, ty: &Ty, s: &str, hint: Option<&Sub>) -> R<Value> {
        let info = self.info(ty)?;
        let Some(Sub::Array(a)) = &info.first else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let el_ty = a.element.ty().clone();
        let el = self.info(&el_ty)?;
        self.spend(s.len() as u64);
        let mut items = Vec::with_capacity(s.len());
        for c in s.chars() {
            let d = Name::character(&format!("'{c}'"));
            match el.positions.get(&d) {
                Some(p) => items.push(Value::Int(i64::from(*p))),
                None => return Err(Stop::Failed),
            }
        }
        let idx = a
            .index
            .first()
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let (left, dir) = match hint.and_then(Sub::array) {
            Some(h)
                if super::instance::same_ty(&h.ty, ty)
                    && h.bounds.as_ref().is_some_and(|b| b.len() == 1) =>
            {
                let b = h
                    .bounds
                    .as_ref()
                    .map(|b| b[0])
                    .unwrap_or(Bounds::new(0, Dir::To, 0));
                (b.left, b.dir)
            }
            _ => match idx.range.left {
                Num::I(l) => (l, idx.range.dir),
                Num::R(_) => return Err(Stop::NotStatic(Why::Typing)),
            },
        };
        let base = self.info(&idx.ty)?.base;
        let bounds = match ops::positional(left, dir, items.len(), base) {
            Ok(b) => b,
            Err(_) => return Err(Stop::NotStatic(Why::Unsupported)),
        };
        Ok(Value::array1(
            bounds,
            ArrayData::pack(a.element.packing(), items),
        ))
    }

    fn physical(&mut self, e: ExprId, value: &Literal, unit: ExprId, ty: &Ty) -> R<Value> {
        let pos = self.unit_pos(unit)?;
        let info = self.info(ty)?;
        let r = match value {
            Literal::Integer(n) => ops::fit(
                n.saturating_mul(i128::from(pos)),
                info.base,
                "the physical literal",
            ),
            Literal::Real(r) => {
                let texts = super::real_literals(self.db, self.cx.arena);
                let exact = texts
                    .iter()
                    .find(|(x, _)| *x == e)
                    .and_then(|(_, t)| literal::physical(t, pos, info.base));
                match exact {
                    Some(v) => v,
                    None => ops::physical_real(r.value(), pos, info.base),
                }
            }
            _ => return Err(Stop::Failed),
        };
        self.time_literal(ty);
        self.at(e, r).map(Value::Int)
    }

    /// A literal of type TIME is globally static, not locally (LRM 9.4.2 a).
    fn time_literal(&mut self, ty: &Ty) {
        if matches!(ty, Ty::Decl(k) if self.lang.of(k) == Some(Lang::Time)) {
            self.global = true;
        }
    }

    fn unit_pos(&mut self, unit: ExprId) -> R<i64> {
        let k = self.decl_of(unit).ok_or(Stop::NotStatic(Why::Typing))?;
        match self.decl_val_at(&k, unit) {
            DeclVal::Unit(u) => u,
            DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// While library packages are elaborated, a read of deferred constant
    /// `key` whose value only the elaboration of the package body that
    /// holds its full declaration gives, before that body is elaborated:
    /// None when the read may go on; otherwise it has no value: it waits
    /// for that body (a stop for [`Why::Need`]), or it closes a cycle of
    /// parts that wait for each other, and is reported, as the result is not
    /// defined (LRM 4.8, 14.2).
    fn early_deferred(&self, key: &DeclKey) -> Option<(Why, Option<Fault>)> {
        let library = self.library.as_ref()?;
        if key.instance.is_some() || library.live.borrow().contains_key(key) {
            return None;
        }
        let (body, full) = super::deferred_full_query(self.db, self.project, key.clone())?;
        let values = super::arena_values(self.db, self.project, body);
        let v = values.decls.get(full.0 as usize)?;
        // Typing gives no value where the units of the package depend on
        // each other through a package body; elaboration gives it.
        let typing = matches!(
            v,
            DeclVal::Deferred(Why::Typing) | DeclVal::Constant(Err(Stop::NotStatic(Why::Typing)))
        );
        if !(typing || super::waits_for_object(v) || super::needs_elaboration(v)) {
            return None;
        }
        let (f, a, k) = crate::infer::split(body);
        let full = crate::resolve::table_query(self.db, f, a, k)
            .key(full)?
            .clone();
        let part = body.unit();
        match library.access(
            part,
            super::env::NeedKind::Deferred,
            super::env::Target::Decl(full.clone()),
        ) {
            super::env::Access::Free => return None,
            super::env::Access::Need => {
                self.lack();
                return Some((Why::Need, None));
            }
            super::env::Access::Report => {}
        }
        let package = crate::resolve::unit_id(self.db, key.arena.unit())
            .map_or_else(|| "?".to_string(), |id| id.primary.to_string());
        Some((
            Why::Order,
            Some(Fault::new(
                code::DEFERRED_EARLY,
                format!(
                    "the deferred constant {} is read before its full declaration, in the body of \
                 package {package}, is elaborated: the elaboration of that body waits, before \
                 it reaches the full declaration, for the part that reads it, so the parts wait \
                 for each other, the result is not defined and the read has no value (LRM 4.8, \
                 14.2)",
                    key.name
                ),
            )),
        ))
    }

    fn name(&mut self, e: ExprId, t: &Typed) -> R<Value> {
        if let Via::Overload(o) = &t.via {
            return match o {
                Overload::Decl(k) => match ty::decl_type(self.db, self.project, k) {
                    DeclTy::Literal(lt) => {
                        let info = self.info(&lt)?;
                        match info.positions.get(&k.name) {
                            Some(p) => Ok(Value::Int(i64::from(*p))),
                            None => Err(Stop::NotStatic(Why::Typing)),
                        }
                    }
                    DeclTy::Alias(_) => Err(Stop::NotStatic(Why::Alias)),
                    // A call of a function without parameters.
                    _ => self.call_decl(e, k),
                },
                Overload::Implicit(..) => Err(Stop::NotStatic(Why::Call)),
            };
        }
        if !self.run.frames.is_empty()
            && let Some(v) = self.local(e)
        {
            return Ok(v);
        }
        let Some(k) = self.decl_of(e) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        self.note_alias(&k, e);
        if self.library.is_some()
            && let Some((why, f)) = self.early_deferred(&k)
        {
            // The result is not defined (LRM 4.8): the read has no value.
            if let Some(f) = f {
                self.report(Some(super::Loc::Expr(e)), f, super::Severity::Warning);
            }
            return Err(Stop::NotStatic(why));
        }
        let v = self.decl_val(&k);
        self.deferred_without_value(&k, &v, e);
        match v {
            DeclVal::Unit(u) => {
                if let DeclTy::Unit(ut) = ty::decl_type(self.db, self.project, &k) {
                    self.time_literal(&ut);
                }
                u.map(Value::Int)
            }
            DeclVal::Constant(c) => {
                let c = c?;
                self.global |= c.global;
                Ok(c.value)
            }
            DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
            DeclVal::Object(_) => Err(Stop::NotStatic(self.object_why(&k))),
            _ => Err(Stop::NotStatic(self.object_why(&k))),
        }
    }

    /// Element `name` of the record that value `v` of `prefix` is, or
    /// designates: a prefix of an access type denotes the object its value
    /// designates (LRM 8.1, 8.3).
    fn record_element(&mut self, prefix: ExprId, name: &Name, v: Value) -> R<Value> {
        let (v, sub) = match self.through(prefix, v)? {
            (v, Some(Sub::Record(r))) => (v, r),
            (v, _) => (v, self.record_sub(prefix)?),
        };
        let i = sub.field(name).ok_or(Stop::NotStatic(Why::Typing))?;
        match v {
            Value::Record(r) => r.get(i).cloned().ok_or(Stop::NotStatic(Why::Typing)),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// Warn that name `e` reads a declaration `k` that elaboration should
    /// give a value but does not ([`Ev::without_value`]).
    #[inline]
    fn deferred_without_value(&mut self, k: &DeclKey, v: &DeclVal, e: ExprId) {
        self.early_read(e);
        if let DeclVal::Deferred(w)
        | DeclVal::Constant(Err(Stop::NotStatic(w)))
        | DeclVal::Subtype(Err(Stop::NotStatic(w)))
        | DeclVal::Object(Err(Stop::NotStatic(w))) = v
            && self.env.is_some()
        {
            self.without_value(k, *w, e);
        }
    }

    /// Warn that name `e` reads the deferred constant `k` during the
    /// elaboration of a block, when elaboration gave its full declaration no
    /// value, for the reason `why` (LRM 4.8), or that it reads `k` in a
    /// package instance of a subprogram, which has no value without the
    /// parameters and variables of the call (14.6).
    #[cold]
    fn without_value(&mut self, k: &DeclKey, why: Why, e: ExprId) {
        // While library packages are elaborated, a declaration that waits
        // for a part is evaluated again once that is elaborated.
        if self.library.as_ref().is_some_and(|l| l.probing()) {
            return;
        }
        if why == Why::Endless {
            self.without_end(k, e);
            return;
        }
        if why == Why::Local && (k.instance.is_some() || self.inst.owner(k) != 0) {
            self.report(
                Some(super::Loc::Expr(e)),
                Fault::new(
                    code::NOT_ELABORATED,
                    format!(
                        "{} is read, but it is of a package instance declared in a subprogram, \
                         which each call elaborates (LRM 14.6): downto elaborates it once, without \
                         the parameters and variables of the call, and that gives it no value",
                        k.name
                    ),
                ),
                super::Severity::Warning,
            );
            return;
        }
        // Library packages that wait for each other are reported where they
        // do (DT0468).
        if !matches!(why, Why::DeferredConstant | Why::Cycle | Why::Parts)
            || !matches!(
                ty::decl_kind(self.db, k),
                Some(DeclKind::Constant { deferred: true })
            )
        {
            return;
        }
        self.report(
            Some(super::Loc::Expr(e)),
            Fault::new(
                code::NOT_ELABORATED,
                format!(
                    "the deferred constant {} is read, but elaboration gives its full declaration \
                     no value, so what depends on it is not known (LRM 4.8)",
                    k.name
                ),
            ),
            super::Severity::Warning,
        );
    }

    /// Warn that name `e` denotes `k` of one of instances without end. What
    /// depends on `k` is not reported again.
    #[cold]
    pub(super) fn without_end(&mut self, k: &DeclKey, e: ExprId) {
        let Some(why) = self.endless(k) else {
            return;
        };
        self.report(
            Some(super::Loc::Expr(e)),
            Fault::new(
                code::NOT_ELABORATED,
                format!(
                    "{} is not known: {why}, {}",
                    k.name,
                    super::instance::ENDLESS
                ),
            ),
            super::Severity::Warning,
        );
    }

    fn object_why(&self, k: &DeclKey) -> Why {
        let (file, ast, key) = crate::infer::split(k.arena);
        let table = table_query(self.db, file, ast, key);
        let Some(d) = table.find(k) else {
            return Why::Object;
        };
        match crate::resolve::arena_tree(self.db, k.arena).decl(d).kind {
            // A parameter, read where a default expression is evaluated.
            DeclKind::InterfaceObject {
                list: hir::ListKind::Parameter,
                ..
            } => Why::Subprogram,
            DeclKind::InterfaceObject {
                class: hir::ObjectClass::Constant,
                ..
            } => Why::Generic,
            DeclKind::GenerateParameter => Why::Generic,
            DeclKind::Subprogram { .. } => Why::Call,
            _ => Why::Object,
        }
    }

    // ---------------------------------------------------------------
    // Operators

    /// The predefined operation an operator or call denotes, if it is one,
    /// with its parameter and result types; kept per expression.
    fn implicit_op(&mut self, e: ExprId, t: &Typed) -> R<Rc<OpSig>> {
        let at = (self.cx.arena, e);
        if let Some(op) = self.ops.get(&at) {
            return Ok(op.clone());
        }
        let op = match &t.via {
            Via::Overload(Overload::Implicit(ty, i)) => {
                let ops = ty::implicit_ops(self.db, self.project, ty);
                let op = ops.get(*i as usize).ok_or(Stop::NotStatic(Why::Typing))?;
                let params: Vec<Ty> = op.params.iter().map(|p| p.ty.clone()).collect();
                let result = op.result.clone().ok_or(Stop::NotStatic(Why::Call))?;
                let arith = match (arith_op(op.name.as_str()), params.as_slice()) {
                    (Some(a), [p0, p1]) => {
                        let rbase = self.info(&result)?.base;
                        let kinds = (self.info(p0)?.kind, self.info(p1)?.kind);
                        Some((a, kinds, rbase))
                    }
                    _ => None,
                };
                Rc::new(OpSig {
                    name: op.name.clone(),
                    params,
                    result,
                    arith,
                })
            }
            Via::Overload(Overload::Decl(_)) => return Err(Stop::NotStatic(Why::Call)),
            _ => return Err(Stop::NotStatic(Why::Typing)),
        };
        self.ops.insert(at, op.clone());
        Ok(op)
    }

    /// Apply the predefined operation `i` of type `ty` to `args`: a generic
    /// subprogram whose actual is a predefined operator (LRM 6.5.6.2).
    pub(crate) fn apply_implicit(
        &mut self,
        e: ExprId,
        ty: &Ty,
        i: u32,
        mut args: Vec<Value>,
    ) -> R<Value> {
        let ops = ty::implicit_ops(self.db, self.project, ty);
        let op = ops.get(i as usize).ok_or(Stop::NotStatic(Why::Typing))?;
        let params: Vec<Ty> = op.params.iter().map(|p| p.ty.clone()).collect();
        let result = op.result.clone().ok_or(Stop::NotStatic(Why::Call))?;
        let name = op.name.clone();
        match (args.len(), params.as_slice()) {
            (1, [p]) => {
                let v = args.pop().ok_or(Stop::NotStatic(Why::Typing))?;
                self.apply_unary(e, name.as_str(), p, &result, v)
            }
            (2, [p0, p1]) => {
                let arith = match arith_op(name.as_str()) {
                    Some(a) => {
                        let rbase = self.info(&result)?.base;
                        let kinds = (self.info(p0)?.kind, self.info(p1)?.kind);
                        Some((a, kinds, rbase))
                    }
                    None => None,
                };
                let sig = OpSig {
                    name,
                    params: params.clone(),
                    result,
                    arith,
                };
                let r = args.pop().ok_or(Stop::NotStatic(Why::Typing))?;
                let l = args.pop().ok_or(Stop::NotStatic(Why::Typing))?;
                self.binary_values(e, &sig, l, r)
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The record subtype of the type of `e`.
    fn record_sub(&mut self, e: ExprId) -> R<Arc<RecordSub>> {
        let ty = self.fact(e).map(|t| t.ty.clone()).ok_or(self.untyped(e))?;
        match &self.info(&ty)?.first {
            Some(Sub::Record(r)) => Ok(r.clone()),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    fn unary(&mut self, e: ExprId, op: UnaryOp, operand: ExprId, t: &Typed) -> R<Value> {
        if let Via::Overload(Overload::Decl(k)) = &t.via {
            return self.call_decl(e, k);
        }
        let sig = self.implicit_op(e, t)?;
        let (name, params, result) = (&sig.name, &sig.params, &sig.result);
        let _ = op;
        let v = self.expr_in(operand, None)?;
        self.apply_unary(e, name.as_str(), &params[0], result, v)
    }

    fn binary(&mut self, e: ExprId, op: BinaryOp, lhs: ExprId, rhs: ExprId, t: &Typed) -> R<Value> {
        if let Via::Overload(Overload::Decl(k)) = &t.via {
            return self.call_decl(e, k);
        }
        let sig = self.implicit_op(e, t)?;
        let _ = op;
        self.apply_binary(e, &sig, lhs, rhs)
    }

    fn apply_unary(&mut self, e: ExprId, name: &str, p: &Ty, result: &Ty, v: Value) -> R<Value> {
        let info = self.info(p)?;
        if let Value::Array(a) = &v {
            self.charge(e, a.len() as u64)?;
        }
        match (name, &v) {
            ("\"+\"", _) => Ok(v),
            ("\"-\"", Value::Int(i)) => {
                let r = ops::int_neg(*i, info.base);
                self.at(e, r).map(Value::Int)
            }
            ("\"-\"", Value::Real(r)) => Ok(Value::Real(Real::new(-r.get()))),
            ("\"abs\"", Value::Int(i)) => {
                let r = ops::int_abs(*i, info.base);
                self.at(e, r).map(Value::Int)
            }
            ("\"abs\"", Value::Real(r)) => Ok(Value::Real(Real::new(r.get().abs()))),
            ("\"not\"", Value::Int(i)) => Ok(self.not(p, *i)),
            ("\"not\"", Value::Array(a)) => {
                let el = self.element_ty(p)?;
                let items: Vec<Value> = a
                    .data
                    .iter()
                    .map(|x| self.not(&el, x.int().unwrap_or(0)))
                    .collect();
                Ok(ops::array(ArrayVal {
                    dims: a.dims.clone(),
                    data: ArrayData::pack(a.data.packing(), items),
                }))
            }
            ("\"??\"", Value::Int(i)) => Ok(Value::boolean(*i == 1)),
            (_, Value::Array(a)) if logic_op(name).is_some() => {
                // A logical reduction (LRM 9.2.2) of BIT or BOOLEAN.
                let op = logic_op(name).unwrap_or(Logic::And);
                let r = ops::reduce(op, a.data.iter().map(|x| x.int() == Some(1)));
                let _ = result;
                Ok(Value::boolean(r))
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    fn not(&mut self, ty: &Ty, i: i64) -> Value {
        if self.is(ty, Lang::StdUlogic) {
            Value::Int(ops::not_ulogic(i))
        } else {
            Value::boolean(i != 1)
        }
    }

    pub(super) fn is(&mut self, ty: &Ty, lang: Lang) -> bool {
        matches!(self.info(ty), Ok(i) if i.lang() == Some(lang))
    }

    fn element_ty(&mut self, ty: &Ty) -> R<Ty> {
        let info = self.info(ty)?;
        match &info.first {
            Some(Sub::Array(a)) => Ok(a.element.ty().clone()),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    fn apply_binary(&mut self, e: ExprId, sig: &OpSig, lhs: ExprId, rhs: ExprId) -> R<Value> {
        let name = sig.name.as_str();
        let l = match self.expr_in(lhs, None) {
            Ok(l) => l,
            // The right operand of a short-circuit operation may not be
            // evaluated (LRM 9.2.1); that of any other one is.
            Err(s) if logic_op(name).is_none() => return Err(self.probe_rest(s, [rhs])),
            Err(s) => return Err(s),
        };
        // The short-circuit operations of BIT and BOOLEAN (LRM 9.2.1).
        if let (Some(op), Value::Int(a)) = (logic_op(name), &l)
            && let Some(r) = ops::short_circuit(op, *a == 1)
        {
            return Ok(Value::boolean(r));
        }
        let r = self.expr_in(rhs, None)?;
        self.binary_values(e, sig, l, r)
    }

    fn binary_values(&mut self, e: ExprId, sig: &OpSig, l: Value, r: Value) -> R<Value> {
        let (name, params, result) = (sig.name.as_str(), &sig.params, &sig.result);
        let [p0, p1] = params.as_slice() else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if let Some((op, kinds, rbase)) = sig.arith {
            return self.arith(e, op, kinds, rbase, l, r);
        }
        // An operation on arrays reads their elements: it is charged one
        // step per element of each array operand before it runs.
        let n = elements(&l).saturating_add(elements(&r));
        if n > 0 {
            self.charge(e, n)?;
        }
        match name {
            "\"=\"" => return Ok(Value::boolean(ops::equal(&l, &r))),
            "\"/=\"" => return Ok(Value::boolean(!ops::equal(&l, &r))),
            "\"<\"" => return Ok(Value::boolean(ops::order(&l, &r).is_lt())),
            "\"<=\"" => return Ok(Value::boolean(ops::order(&l, &r).is_le())),
            "\">\"" => return Ok(Value::boolean(ops::order(&l, &r).is_gt())),
            "\">=\"" => return Ok(Value::boolean(ops::order(&l, &r).is_ge())),
            "\"&\"" => return self.concat(e, p0, p1, result, l, r),
            "minimum" | "maximum" => {
                let lt = ops::order(&l, &r).is_lt();
                return Ok(if (name == "minimum") == lt { l } else { r });
            }
            _ => {}
        }
        if let Some(op) = matching_op(name) {
            return self.matching(e, op, p0, l, r);
        }
        if let Some(op) = logic_op(name) {
            return self.logical(e, op, l, r);
        }
        if let Some(op) = shift_op(name) {
            let (Value::Array(a), Value::Int(n)) = (&l, &r) else {
                return Err(Stop::NotStatic(Why::Typing));
            };
            return Ok(ops::array(ops::shift(op, a, *n, Value::Int(0))));
        }
        Err(Stop::NotStatic(Why::Unsupported))
    }

    fn arith(
        &mut self,
        e: ExprId,
        op: Arith,
        kinds: (Option<Kind>, Option<Kind>),
        rbase: (i64, i64),
        l: Value,
        r: Value,
    ) -> R<Value> {
        use Kind::*;
        let out = match (kinds, &l, &r) {
            ((Some(Real), Some(Int)), Value::Real(a), Value::Int(b)) if op == Arith::Pow => {
                ops::real_pow(a.get(), *b).map(Value::Real)
            }
            ((_, _), Value::Int(a), Value::Int(b)) => {
                // Integer and physical arithmetic, and the quotient of two
                // physical values, a universal integer (LRM 9.2.7).
                ops::int(op, *a, *b, rbase).map(Value::Int)
            }
            ((_, _), Value::Real(a), Value::Real(b)) => {
                ops::real(op, a.get(), b.get()).map(Value::Real)
            }
            // Physical times and divided by REAL (LRM 9.2.7); see phys_real.
            ((Some(Phys), Some(Real)), Value::Int(p), Value::Real(f)) => {
                phys_real(op, *p, f.get(), rbase)
            }
            ((Some(Real), Some(Phys)), Value::Real(f), Value::Int(p)) if op == Arith::Mul => {
                phys_real(op, *p, f.get(), rbase)
            }
            // The mixed universal operators (LRM 9.5).
            ((_, _), Value::Real(a), Value::Int(b)) => {
                ops::real(op, a.get(), *b as f64).map(Value::Real)
            }
            ((_, _), Value::Int(a), Value::Real(b)) if op == Arith::Mul => {
                ops::real(op, *a as f64, b.get()).map(Value::Real)
            }
            _ => return Err(Stop::NotStatic(Why::Typing)),
        };
        self.at(e, out)
    }

    fn logical(&mut self, e: ExprId, op: Logic, l: Value, r: Value) -> R<Value> {
        let b = |v: &Value| v.int() == Some(1);
        match (&l, &r) {
            (Value::Int(_), Value::Int(_)) => Ok(Value::boolean(ops::logic(op, b(&l), b(&r)))),
            (Value::Array(x), Value::Array(y)) => {
                if x.len() != y.len() {
                    return self.fail(
                        e,
                        Fault::new(
                            code::LENGTH,
                            format!(
                                "the operands of {} have lengths {} and {}",
                                logic_word(op),
                                x.len(),
                                y.len()
                            ),
                        ),
                    );
                }
                let items = x
                    .data
                    .iter()
                    .zip(y.data.iter())
                    .map(|(p, q)| Value::boolean(ops::logic(op, b(&p), b(&q))));
                Ok(ops::array(ArrayVal {
                    dims: x.dims.clone(),
                    data: ArrayData::pack(x.data.packing(), items),
                }))
            }
            (Value::Array(x), Value::Int(_)) | (Value::Int(_), Value::Array(x)) => {
                let scalar_left = matches!(l, Value::Int(_));
                let s = if scalar_left { b(&l) } else { b(&r) };
                let items = x.data.iter().map(|p| {
                    let v = if scalar_left {
                        ops::logic(op, s, b(&p))
                    } else {
                        ops::logic(op, b(&p), s)
                    };
                    Value::boolean(v)
                });
                Ok(ops::array(ArrayVal {
                    dims: x.dims.clone(),
                    data: ArrayData::pack(x.data.packing(), items),
                }))
            }
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// `v ?= w` for values of type `ty`, scalar or one-dimensional array.
    pub(super) fn matching_eq(&mut self, at: ExprId, ty: &Ty, v: Value, w: Value) -> R<Value> {
        self.matching(at, Matching::Eq, ty, v, w)
    }

    /// Whether `ty`, or its element type, is STD_ULOGIC.
    pub(super) fn is_ulogic_ty(&mut self, ty: &Ty) -> bool {
        let el = match self.info(ty).map(|i| i.first.clone()) {
            Ok(Some(Sub::Array(a))) => a.element.ty().clone(),
            _ => ty.clone(),
        };
        self.is(&el, Lang::StdUlogic)
    }

    fn matching(&mut self, e: ExprId, op: Matching, p: &Ty, l: Value, r: Value) -> R<Value> {
        let (el, is_array) = match self.info(p)?.first.clone() {
            Some(Sub::Array(a)) => (a.element.ty().clone(), true),
            _ => (p.clone(), false),
        };
        let ulogic = self.is(&el, Lang::StdUlogic);
        let one = |op: Matching, a: i64, b: i64| {
            if ulogic {
                ops::match_ulogic(op, a, b)
            } else {
                ops::match_bit(op, a, b)
            }
        };
        if !is_array {
            let (Value::Int(a), Value::Int(b)) = (&l, &r) else {
                return Err(Stop::NotStatic(Why::Typing));
            };
            // A '-' operand of a matching ordering operator of STD_ULOGIC
            // is reported as by a failed assertion of severity ERROR, and
            // the tables still give the value (LRM 9.2.3).
            if ulogic
                && !matches!(op, Matching::Eq | Matching::Ne)
                && (*a == ops::DONT_CARE || *b == ops::DONT_CARE)
            {
                self.warn(
                    e,
                    code::DONT_CARE,
                    "STD_LOGIC_1164: '-' operand for matching ordering operator (LRM 9.2.3, severity ERROR)",
                );
            }
            return Ok(Value::Int(one(op, *a, *b)));
        }
        let (Value::Array(x), Value::Array(y)) = (&l, &r) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if x.len() != y.len() {
            return self.fail(
                e,
                Fault::new(
                    code::LENGTH,
                    format!(
                        "the operands of a matching operator have lengths {} and {}",
                        x.len(),
                        y.len()
                    ),
                ),
            );
        }
        // Array forms: the unary `and` of the elementwise `?=`, negated for
        // `?/=` (LRM 9.2.3).
        let mut eqs = x
            .data
            .iter()
            .zip(y.data.iter())
            .map(|(p, q)| one(Matching::Eq, p.int().unwrap_or(0), q.int().unwrap_or(0)));
        let all = if ulogic {
            ops::and_ulogic(eqs)
        } else {
            i64::from(eqs.all(|v| v == 1))
        };
        Ok(Value::Int(match op {
            Matching::Eq => all,
            Matching::Ne if ulogic => ops::not_ulogic(all),
            Matching::Ne => 1 - all,
            _ => return Err(Stop::NotStatic(Why::Typing)),
        }))
    }

    /// Concatenation (LRM 9.2.5).
    fn concat(&mut self, e: ExprId, p0: &Ty, p1: &Ty, result: &Ty, l: Value, r: Value) -> R<Value> {
        let info = self.info(result)?;
        let Some(Sub::Array(a)) = info.first.clone() else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let s = a
            .index
            .first()
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let Some(sb) = s.range.bounds() else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let base = self.info(&s.ty)?.base;
        let packing = a.element.packing();
        let one = Bounds::new(sb.left, sb.dir, sb.left);
        let as_array = |v: Value, is_array: bool| -> Option<Arc<ArrayVal>> {
            if is_array {
                match v {
                    Value::Array(x) => Some(x),
                    _ => None,
                }
            } else {
                Some(Arc::new(ops::single(v, one, packing)))
            }
        };
        let (Some(x), Some(y)) = (as_array(l, p0 == result), as_array(r, p1 == result)) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if x.is_empty() && y.is_empty() {
            return Ok(Value::Array(y));
        }
        let n = x.len() + y.len();
        let bounds = match ops::positional(sb.left, sb.dir, n, base) {
            Ok(b) => b,
            Err(f) => return self.fail(e, f),
        };
        // The bounds of a non-null result must belong to S.
        if !s.range.contains(&Value::Int(bounds.right)) {
            let msg = format!(
                "the concatenation of {n} elements has index range {} {} {}, outside the index subtype {}",
                bounds.left,
                bounds.dir.word(),
                bounds.right,
                self.subtype_text(&s)
            );
            return self.fail(e, Fault::new(code::RANGE, msg));
        }
        // A left operand held nowhere else, as the result of the operator
        // before it in a chain, is extended in place.
        let (v, copied) = match Arc::try_unwrap(x) {
            Ok(owned) => ops::concat_owned(owned, &y, bounds, packing),
            Err(shared) => (ops::concat(&shared, &y, bounds, packing), n),
        };
        self.db.note_steps("eval concatenation element", copied);
        Ok(ops::array(v))
    }

    // ---------------------------------------------------------------
    // Applications: calls, conversions, indexed names and slices

    fn apply(
        &mut self,
        e: ExprId,
        prefix: ExprId,
        args: &[Assoc],
        t: &Typed,
        hint: Option<&Sub>,
    ) -> R<Value> {
        let _ = hint;
        match &t.via {
            Via::Conversion => {
                let [
                    Assoc {
                        formal: None,
                        actual: Actual::Expr(x),
                    },
                ] = args
                else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let sub = self.mark(prefix)?;
                let from = self
                    .fact(*x)
                    .map(|f| f.ty.clone())
                    .ok_or(self.untyped(*x))?;
                let v = self.expr_in(*x, None)?;
                self.conversion(e, v, &from, &sub)
            }
            Via::Attribute(_) => self.attribute(e, prefix, args, t),
            Via::Overload(Overload::Implicit(..)) => {
                let sig = self.implicit_op(e, t)?;
                let (name, params, result) = (&sig.name, &sig.params, &sig.result);
                let mut xs = Vec::new();
                for a in args {
                    match a {
                        Assoc {
                            formal: None,
                            actual: Actual::Expr(x),
                        } => xs.push(*x),
                        _ => return Err(Stop::NotStatic(Why::Unsupported)),
                    }
                }
                if name.as_str().starts_with("to_") {
                    let r = self.conversion_op(e, name.as_str(), params, result, &xs)?;
                    if let Some(v) = r {
                        return Ok(v);
                    }
                }
                match (xs.as_slice(), params.as_slice()) {
                    ([x], [_]) if name.as_str() == "endfile" => {
                        let f = self.file_actual(*x)?;
                        self.endfile(*x, &f)
                    }
                    ([x], [p]) => {
                        let v = self.expr_in(*x, None)?;
                        self.apply_unary(e, name.as_str(), p, result, v)
                    }
                    ([l, r], [_, _]) => self.apply_binary(e, &sig, *l, *r),
                    _ => Err(Stop::NotStatic(Why::Unsupported)),
                }
            }
            Via::Overload(Overload::Decl(k)) => self.call_decl(e, k),
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The element of the array that value `p` of `prefix` is or
    /// designates (LRM 8.4).
    fn index(&mut self, prefix: ExprId, args: &[Assoc], p: Value) -> R<Value> {
        let (p, _) = self.through(prefix, p)?;
        let Value::Array(a) = p else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if args.len() != a.dims.len() {
            return Err(Stop::NotStatic(Why::Typing));
        }
        let mut offset = 0usize;
        for (i, (arg, b)) in args.iter().zip(a.dims.clone()).enumerate() {
            let Actual::Expr(x) = arg.actual else {
                return Err(Stop::NotStatic(Why::Typing));
            };
            let v = self
                .expr_in(x, None)?
                .int()
                .ok_or(Stop::NotStatic(Why::Typing))?;
            let Some(o) = b.offset(v) else {
                return self.index_fault(prefix, x, i, v, b);
            };
            let stride: usize = a.dims[i + 1..].iter().map(|d| d.len() as usize).product();
            offset += o * stride;
        }
        Ok(a.data.get(offset))
    }

    /// Report index `v` of dimension `i`, outside the index range `b` of
    /// the array `prefix` denotes (LRM 8.4).
    pub(crate) fn index_fault<T>(
        &mut self,
        prefix: ExprId,
        x: ExprId,
        i: usize,
        v: i64,
        b: Bounds,
    ) -> R<T> {
        let ty = self.index_ty(prefix, i);
        let shown = match &ty {
            Some(t) => self.show(&Value::Int(v), t)?,
            None => v.to_string(),
        };
        let msg = format!(
            "index {shown} is outside the index range {} {} {}",
            self.show_pos(b.left, ty.as_ref())?,
            b.dir.word(),
            self.show_pos(b.right, ty.as_ref())?
        );
        self.fail(x, Fault::new(code::INDEX, msg))
    }

    fn index_ty(&mut self, prefix: ExprId, i: usize) -> Option<Ty> {
        let t = self.fact(prefix)?.ty.clone();
        match &self.info(&t).ok()?.first {
            Some(Sub::Array(a)) => a.index.get(i).map(|s| s.ty.clone()),
            _ => None,
        }
    }

    /// The slice `e` of the array that value `p` of `prefix` is or
    /// designates (LRM 8.5).
    fn slice(&mut self, e: ExprId, prefix: ExprId, args: &[Assoc], p: Value) -> R<Value> {
        let (p, _) = self.through(prefix, p)?;
        let Value::Array(a) = p else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let [
            Assoc {
                actual: Actual::Expr(r),
                ..
            },
        ] = args
        else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let (range, _) = self.range(*r)?;
        let s = range.bounds().ok_or(Stop::NotStatic(Why::Typing))?;
        let (from, n) = self.slice_of(*r, &a, s)?;
        // A slice copies its elements: charged per element first.
        self.charge(e, n as u64)?;
        let items = (from..from + n).map(|i| a.data.get(i));
        Ok(Value::array1(s, ArrayData::pack(a.data.packing(), items)))
    }

    /// The offset and length of slice `s` of array `a`. A slice, null or
    /// not, has the direction of its prefix; only a null slice may have
    /// bounds outside the prefix's index range (LRM 8.5).
    pub(super) fn slice_of(&mut self, r: ExprId, a: &ArrayVal, s: Bounds) -> R<(usize, usize)> {
        self.slice_in(r, a.dims[0], s)
    }

    /// The offset and length of slice `s` of a prefix with the index range
    /// `b`, checked as [`Ev::slice_of`] checks it.
    pub(crate) fn slice_in(&mut self, r: ExprId, b: Bounds, s: Bounds) -> R<(usize, usize)> {
        if s.dir != b.dir {
            let msg = format!(
                "slice {} {} {} is {}, but its prefix has the index range {} {} {}",
                s.left,
                s.dir.word(),
                s.right,
                if s.dir == Dir::To {
                    "ascending"
                } else {
                    "descending"
                },
                b.left,
                b.dir.word(),
                b.right
            );
            if let Some(open) = &mut self.open {
                open.against = Some(r);
            }
            return self.fail(r, Fault::new(code::INDEX, msg));
        }
        if s.is_null() {
            return Ok((0, 0));
        }
        if !b.contains(s.left) || !b.contains(s.right) {
            let msg = format!(
                "slice {} {} {} is outside the index range {} {} {}",
                s.left,
                s.dir.word(),
                s.right,
                b.left,
                b.dir.word(),
                b.right
            );
            return self.fail(r, Fault::new(code::INDEX, msg));
        }
        Ok((b.offset(s.left).unwrap_or(0), s.len() as usize))
    }

    /// A type conversion (LRM 9.3.6).
    fn conversion(&mut self, e: ExprId, v: Value, from: &Ty, sub: &Sub) -> R<Value> {
        // Converting a composite value reads each of its scalar elements.
        let n = elements(&v);
        if n > 0 {
            self.charge(e, n)?;
        }
        match (sub, &v) {
            (Sub::Scalar(s), _) => {
                let info = self.info(&s.ty)?;
                let converted = match (info.kind, &v) {
                    (Some(Kind::Int), Value::Int(_)) => v.clone(),
                    (Some(Kind::Int), Value::Real(r)) => {
                        let r = ops::round(r.get(), info.base);
                        Value::Int(self.at(e, r)?)
                    }
                    (Some(Kind::Real), Value::Int(i)) => Value::Real(ops::to_real(*i)),
                    (Some(Kind::Real), Value::Real(_)) => v.clone(),
                    (Some(_), Value::Int(_)) => v.clone(),
                    _ => return Err(Stop::NotStatic(Why::Typing)),
                };
                if let Value::Int(i) = converted
                    && matches!(info.kind, Some(Kind::Int))
                {
                    let r = ops::fit(i128::from(i), info.base, "the conversion");
                    self.at(e, r)?;
                }
                self.conform(e, converted, sub)
            }
            (Sub::Array(a), Value::Array(x)) => {
                let from_info = self.info(from)?;
                let Some(Sub::Array(fa)) = from_info.first.clone() else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                // Elements of a closely related element type convert one
                // by one; elements of the same type keep their values.
                let el_same = fa.element.ty() == a.element.ty();
                let data = if el_same {
                    x.data.clone()
                } else {
                    let mut items = Vec::new();
                    for item in x.data.iter() {
                        let el_from = fa.element.ty().clone();
                        items.push(self.conversion(e, item, &el_from, &a.element)?);
                    }
                    ArrayData::pack(a.element.packing(), items)
                };
                let dims = match &a.bounds {
                    Some(_) => x.dims.clone(),
                    None => {
                        let mut dims = Vec::new();
                        for (i, b) in x.dims.iter().enumerate() {
                            let ti = a
                                .index
                                .get(i)
                                .cloned()
                                .ok_or(Stop::NotStatic(Why::Typing))?;
                            let fi = fa
                                .index
                                .get(i)
                                .cloned()
                                .ok_or(Stop::NotStatic(Why::Typing))?;
                            let related = super::instance::same_ty(&ti.ty, &fi.ty)
                                || (matches!(ti.kind, Kind::Int) && matches!(fi.kind, Kind::Int));
                            if related {
                                dims.push(*b);
                            } else {
                                let Some(tb) = ti.range.bounds() else {
                                    return Err(Stop::NotStatic(Why::Typing));
                                };
                                let base = self.info(&ti.ty)?.base;
                                let nb = ops::positional(tb.left, tb.dir, b.len() as usize, base);
                                dims.push(self.at(e, nb)?);
                            }
                        }
                        dims
                    }
                };
                let v = ops::array(ArrayVal { dims, data });
                self.conform(e, v, sub)
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The implicit subtype conversion of a value to `sub` (LRM 5.3.2.2,
    /// 9.3.6, 10.6.2.1): a scalar must belong to the range, an array of a
    /// constrained subtype must have the same length in each dimension and
    /// takes the subtype's index ranges, and each element must belong to
    /// the element subtype. Returns the value and the subtype it now has.
    /// [`Self::convert_to`] for a caller that needs only the value: a
    /// scalar value in range is kept without copying its subtype.
    pub(crate) fn conform(&mut self, e: ExprId, v: Value, sub: &Sub) -> R<Value> {
        if let Sub::Scalar(s) = sub
            && s.range.contains(&v)
        {
            return Ok(v);
        }
        Ok(self.convert_to(e, v, sub)?.0)
    }

    pub(crate) fn convert_to(&mut self, e: ExprId, v: Value, sub: &Sub) -> R<(Value, Sub)> {
        match (sub, &v) {
            (Sub::Scalar(s), _) => {
                if !s.range.contains(&v) {
                    let shown = self.show(&v, &s.ty)?;
                    let of = self.show_range(&s.range, &s.ty)?;
                    return self.fail(
                        e,
                        Fault::new(
                            code::RANGE,
                            format!(
                                "value {shown} is outside the range {of} of {}",
                                self.sub_name(sub)
                            ),
                        ),
                    );
                }
                Ok((v, sub.clone()))
            }
            (Sub::Array(a), Value::Array(x)) => {
                self.db.note_steps("converted element", x.data.len());
                let dims = match &a.bounds {
                    Some(dims) => {
                        if dims.len() != x.dims.len() {
                            return Err(Stop::NotStatic(Why::Typing));
                        }
                        for (d, have) in dims.iter().zip(&x.dims) {
                            if d.len() != have.len() {
                                return self.fail(
                                    e,
                                    Fault::new(
                                        code::LENGTH,
                                        format!(
                                            "value of length {} does not match the length {} of {}",
                                            have.len(),
                                            d.len(),
                                            self.sub_name(sub)
                                        ),
                                    ),
                                );
                            }
                        }
                        dims.clone()
                    }
                    None => {
                        for (b, idx) in x.dims.iter().zip(&a.index) {
                            if !b.is_null()
                                && !(idx.range.contains(&Value::Int(b.left))
                                    && idx.range.contains(&Value::Int(b.right)))
                            {
                                let msg = format!(
                                    "index range {} {} {} is outside the index subtype {}",
                                    b.left,
                                    b.dir.word(),
                                    b.right,
                                    self.subtype_text(idx)
                                );
                                return self.fail(e, Fault::new(code::RANGE, msg));
                            }
                        }
                        x.dims.clone()
                    }
                };
                if self.meter.is_some() {
                    let same = matches!(a.element, Sub::Scalar(_) | Sub::Other(_));
                    if !same || dims != x.dims {
                        self.count(e, x.data.len() as u64)?;
                    }
                }
                let mut data = None;
                match &a.element {
                    Sub::Scalar(es) => {
                        let whole = self.base_sub(&es.ty).ok();
                        if whole.as_ref() != Some(&a.element) {
                            for item in x.data.iter() {
                                if !es.range.contains(&item) {
                                    let shown = self.show(&item, &es.ty)?;
                                    let msg = format!(
                                        "element {shown} is outside the element subtype {}",
                                        self.sub_name(&a.element)
                                    );
                                    return self.fail(e, Fault::new(code::RANGE, msg));
                                }
                            }
                        }
                    }
                    // Each composite element converts to the element
                    // subtype in turn.
                    Sub::Array(_) | Sub::Record(_) => {
                        let mut items = Vec::with_capacity(x.data.len());
                        for item in x.data.iter() {
                            items.push(self.conform(e, item, &a.element)?);
                        }
                        data = Some(ArrayData::pack(a.element.packing(), items));
                    }
                    Sub::Other(_) => {}
                }
                let out = Sub::constrained(a, dims.clone());
                let v = if dims == x.dims && data.is_none() {
                    v
                } else {
                    ops::array(ArrayVal {
                        dims,
                        data: data.unwrap_or_else(|| x.data.clone()),
                    })
                };
                Ok((v, out))
            }
            (Sub::Record(r), Value::Record(fields)) => {
                if fields.len() != r.fields.len() {
                    return Err(Stop::NotStatic(Why::Typing));
                }
                self.count(e, fields.len() as u64)?;
                let mut out = Vec::with_capacity(fields.len());
                let mut subs = Vec::with_capacity(fields.len());
                for ((name, s), f) in r.fields.iter().zip(fields.iter()) {
                    let (v, s) = self.convert_to(e, f.clone(), s)?;
                    out.push(v);
                    subs.push((name.clone(), s));
                }
                let sub = Sub::Record(Arc::new(RecordSub {
                    name: r.name.clone(),
                    ty: r.ty.clone(),
                    fields: subs,
                    levels: r.levels,
                }));
                Ok((Value::Record(Arc::new(out)), sub))
            }
            // An access value, file object or protected object belongs to
            // its type; an access subtype constrains no value here.
            (Sub::Other(_), Value::Access(_) | Value::File(_) | Value::Protected(_)) => {
                Ok((v, sub.clone()))
            }
            (Sub::Other(_), _) => Err(Stop::NotStatic(Why::Unsupported)),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    // ---------------------------------------------------------------
    // Attributes (LRM 16.2.2, 16.2.3)

    /// The subtype an attribute prefix denotes: a type mark, or the
    /// subtype of an object of a static subtype (LRM 9.4.2 f, g).
    fn prefix_sub(&mut self, p: ExprId) -> R<Sub> {
        // A prefix that is a dereference, or of an access type, denotes the
        // object the access value designates (LRM 8.1, 16.2).
        if matches!(self.fact(p).map(|t| &t.via), Some(Via::Dereference)) {
            let Expr::Selected { prefix, .. } = self.expr(p) else {
                return Err(Stop::NotStatic(Why::Typing));
            };
            let v = self.expr_in(prefix, None)?;
            return self.designated_subtype(prefix, &v);
        }
        let s = self.prefix_sub_of(p)?;
        if let Sub::Other(o) = &s
            && self.class_of(&o.ty) == Some(ty::Class::Access)
        {
            let v = self.expr_in(p, None)?;
            return self.designated_subtype(p, &v);
        }
        Ok(s)
    }

    fn prefix_sub_of(&mut self, p: ExprId) -> R<Sub> {
        // An element or a slice of an object, whose subtype follows from
        // that of the object (LRM 8.3 to 8.5).
        if matches!(
            self.fact(p).map(|t| &t.via),
            Some(Via::Element(_) | Via::Index | Via::Slice)
        ) {
            return self
                .object_sub(p, true)?
                .ok_or(Stop::NotStatic(Why::Attribute));
        }
        match self.expr(p) {
            Expr::Name(_) | Expr::Selected { .. } => {
                let Some(k) = self.decl_of(p) else {
                    return Err(Stop::NotStatic(Why::Attribute));
                };
                self.note_alias(&k, p);
                let v = self.decl_val(&k);
                self.deferred_without_value(&k, &v, p);
                match v {
                    DeclVal::Subtype(s) => s,
                    DeclVal::Constant(c) => c.map(|c| {
                        self.global |= c.global;
                        c.sub
                    }),
                    DeclVal::Object(s) => s,
                    DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                    DeclVal::None if self.views => {
                        match self.env.as_ref().and_then(|env| env.alias(&k)) {
                            Some(s) => Ok(s.clone()),
                            None => self.mark(p),
                        }
                    }
                    _ => self.mark(p),
                }
            }
            Expr::Attribute { .. } => self.mark(p),
            // The object an external name denotes, bound by elaboration
            // (LRM 8.7).
            Expr::External { .. } => self
                .object_sub(p, true)?
                .ok_or(Stop::NotStatic(Why::Attribute)),
            _ => Err(Stop::NotStatic(Why::Attribute)),
        }
    }

    /// The index ranges of an array prefix.
    fn prefix_array(&mut self, p: ExprId) -> R<Arc<ArrayFacts>> {
        let s = self.prefix_sub(p)?;
        match s {
            Sub::Array(a) => match &a.bounds {
                Some(dims) => Ok(Arc::new(ArrayFacts {
                    dims: dims.clone(),
                    index: a.index.clone(),
                })),
                None => Err(Stop::NotStatic(self.open_why(p))),
            },
            _ => Err(Stop::NotStatic(Why::Attribute)),
        }
    }

    /// An attribute name `e`, whose attribute is `a`, with arguments.
    fn attribute(&mut self, e: ExprId, a: ExprId, args: &[Assoc], t: &Typed) -> R<Value> {
        let Expr::Attribute {
            prefix,
            designator: Some(d),
            ..
        } = self.expr(a)
        else {
            return Err(Stop::NotStatic(Why::Attribute));
        };
        let name = d.as_str().to_owned();
        if matches!(name.as_str(), "instance_name" | "path_name") {
            // Globally static (LRM 9.4.3 j).
            let Some(path) = self.package_path(prefix)? else {
                return Err(Stop::NotStatic(Why::Attribute));
            };
            self.global = true;
            return self.string(&t.ty, &path, None);
        }
        let array_attr = matches!(
            name.as_str(),
            "left" | "right" | "high" | "low" | "length" | "ascending"
        ) && matches!(self.prefix_sub(prefix), Ok(Sub::Array(_)));
        if array_attr {
            let n = self.dimension(args)?;
            let facts = self.prefix_array(prefix)?;
            let Some(b) = facts.dims.get(n - 1).copied() else {
                return Err(Stop::NotStatic(Why::Typing));
            };
            return Ok(match name.as_str() {
                "left" => Value::Int(b.left),
                "right" => Value::Int(b.right),
                "high" => Value::Int(b.high()),
                "low" => Value::Int(b.low()),
                "ascending" => Value::boolean(b.dir == Dir::To),
                _ => {
                    let r = ops::fit(b.len() as i128, ops::I64, "'length");
                    Value::Int(self.at(e, r)?)
                }
            });
        }
        let sub = self.prefix_sub(prefix)?;
        let Sub::Scalar(s) = sub else {
            return Err(Stop::NotStatic(Why::Attribute));
        };
        let arg = |ev: &mut Self| -> R<(ExprId, Value)> {
            match args {
                [
                    Assoc {
                        formal: None,
                        actual: Actual::Expr(x),
                    },
                ] => Ok((*x, ev.expr_in(*x, None)?)),
                _ => Err(Stop::NotStatic(Why::Typing)),
            }
        };
        let r = s.range;
        let is_null = r.is_null();
        match name.as_str() {
            "left" => Ok(r.left.value()),
            "right" => Ok(r.right.value()),
            "high" => Ok(r.high().value()),
            "low" => Ok(r.low().value()),
            "ascending" => Ok(Value::boolean(r.dir == Dir::To)),
            "pos" => {
                let (x, v) = arg(self)?;
                self.restrict(x, &v, &s, "'pos")?;
                Ok(v)
            }
            "val" => {
                let (x, v) = arg(self)?;
                let _ = x;
                if !r.contains(&v) {
                    let shown = match &v {
                        Value::Int(i) => i.to_string(),
                        _ => "?".into(),
                    };
                    let msg = format!(
                        "{}'val({shown}) has no value: the position is outside {}",
                        self.scalar_name(&s),
                        self.show_range(&r, &s.ty)?
                    );
                    return self.fail(e, Fault::new(code::ATTRIBUTE, msg));
                }
                Ok(v)
            }
            "succ" | "pred" | "leftof" | "rightof" => {
                let (x, v) = arg(self)?;
                let Value::Int(i) = v else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                self.restrict(x, &v, &s, &format!("'{name}"))?;
                let up = match name.as_str() {
                    "succ" => true,
                    "pred" => false,
                    "rightof" => r.dir == Dir::To,
                    _ => r.dir == Dir::Downto,
                };
                let edge = match name.as_str() {
                    "succ" => r.high(),
                    "pred" => r.low(),
                    "rightof" => r.right,
                    _ => r.left,
                };
                if is_null || Num::I(i) == edge {
                    let shown = self.show(&v, &s.ty)?;
                    return self.fail(
                        e,
                        Fault::new(
                            code::ATTRIBUTE,
                            format!("{}'{name}({shown}) has no value", self.scalar_name(&s)),
                        ),
                    );
                }
                Ok(Value::Int(if up { i + 1 } else { i - 1 }))
            }
            "image" => {
                let (x, v) = arg(self)?;
                self.restrict(x, &v, &s, "'image")?;
                let text = self.image(&v, &s.ty)?;
                let result = t.ty.clone();
                self.string(&result, &text, None)
            }
            "value" => {
                let (x, v) = arg(self)?;
                let Some(text) = self.text_of(&v) else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let parsed = self.parse_value(&text, &s.ty)?;
                match parsed {
                    Some(p) => {
                        if !r.contains(&p) {
                            let shown = self.show(&p, &s.ty)?;
                            let msg = format!(
                                "{}'value(\"{text}\") is {shown}, outside the range {}",
                                self.scalar_name(&s),
                                self.show_range(&r, &s.ty)?
                            );
                            return self.fail(x, Fault::new(code::ATTRIBUTE, msg));
                        }
                        Ok(p)
                    }
                    None => {
                        let msg = format!(
                            "\"{text}\" is not the string representation of a value of {}",
                            self.scalar_name(&s)
                        );
                        self.fail(x, Fault::new(code::ATTRIBUTE, msg))
                    }
                }
            }
            _ => Err(Stop::NotStatic(Why::Attribute)),
        }
    }

    /// The argument of 'POS, 'SUCC, 'IMAGE and their kind must belong to
    /// the subtype of the prefix (LRM 16.2.2).
    fn restrict(&mut self, x: ExprId, v: &Value, s: &Scalar, what: &str) -> R<()> {
        if s.range.contains(v) {
            return Ok(());
        }
        let shown = self.show(v, &s.ty)?;
        let msg = format!(
            "the argument {shown} of {}{what} is outside its range {}",
            self.scalar_name(s),
            self.show_range(&s.range, &s.ty)?
        );
        self.fail(x, Fault::new(code::ATTRIBUTE, msg))
    }

    /// The string representation of a scalar for 'IMAGE (LRM 5.7, 16.2.2).
    /// A floating value has an implementation-defined form here and is not
    /// evaluated.
    fn image(&mut self, v: &Value, ty: &Ty) -> R<String> {
        let info = self.info(ty)?;
        match (info.kind, v) {
            (Some(Kind::Enum(_)), Value::Int(i)) => {
                let n = info.literals.get(*i as usize).ok_or(Stop::Failed)?;
                Ok(n.as_str().to_owned())
            }
            (Some(Kind::Int), Value::Int(i)) => Ok(i.to_string()),
            (Some(Kind::Phys), Value::Int(i)) => {
                let unit = self.primary_unit(ty)?;
                Ok(format!("{i} {unit}"))
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// TO_STRING of a scalar: its string representation (LRM 5.2.6, 5.7).
    pub(super) fn string_of(&mut self, p: &Ty, result: &Ty, v: Value) -> R<Value> {
        let info = self.info(p)?;
        let text = match (info.kind, &v) {
            (Some(Kind::Enum(_)), Value::Int(i)) => {
                let n = info.literals.get(*i as usize).ok_or(Stop::Failed)?;
                let s = n.as_str();
                // A character literal is represented by its character.
                match s.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')) {
                    Some(c) => c.to_owned(),
                    None => s.trim_matches('\\').replace("\\\\", "\\"),
                }
            }
            (Some(Kind::Int | Kind::Phys), Value::Int(_)) => self.image(&v, p)?,
            _ => return Err(Stop::NotStatic(Why::Unsupported)),
        };
        self.string(result, &text, None)
    }

    /// The declaration of the unit `name` of physical type `ty`.
    pub(super) fn unit_key(&self, ty: &Ty, name: &Name) -> Option<DeclKey> {
        let Ty::Decl(tk) = ty else {
            return None;
        };
        let (file, ast, key) = crate::infer::split(tk.arena);
        let table = table_query(self.db, file, ast, key);
        table.keys.iter().flatten().find_map(|k| {
            (k.name == *name
                && k.region == tk.region
                && ty::decl_type(self.db, self.project, k) == DeclTy::Unit(ty.clone()))
            .then(|| k.clone())
        })
    }

    fn primary_unit(&mut self, ty: &Ty) -> R<String> {
        let info = self.info(ty)?;
        match info.def.as_ref().map(|d| &d.kind) {
            Some(TypeKind::Physical { units }) => units
                .first()
                .map(|u| u.as_str().to_owned())
                .ok_or(Stop::Failed),
            _ => Err(Stop::Failed),
        }
    }

    /// The characters of a STRING value.
    pub(super) fn text_of(&mut self, v: &Value) -> Option<String> {
        let a = v.array()?;
        let ch = self.lang.key(Lang::Character).cloned()?;
        let info = self.info(&Ty::Decl(ch)).ok()?;
        let mut out = String::new();
        for x in a.data.iter() {
            let n = info.literals.get(x.int()? as usize)?;
            let s = n.as_str();
            match s.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')) {
                Some(c) => out.push_str(c),
                // A non-graphic character: not part of any literal.
                None => out.push('\u{1}'),
            }
        }
        Some(out)
    }

    /// T'VALUE: the value of `ty` whose string representation is `text`
    /// (LRM 16.2.2, 5.7), ignoring leading and trailing whitespace.
    pub(super) fn parse_value(&mut self, text: &str, ty: &Ty) -> R<Option<Value>> {
        let info = self.info(ty)?;
        let s = text.trim_matches(|c: char| c == ' ' || c == '\u{a0}' || c == '\t');
        match info.kind {
            Some(Kind::Enum(_)) => {
                let key = if s.starts_with('\'') {
                    Name::character(s)
                } else if s.starts_with('\\') || valid_identifier(s) {
                    Name::new(s)
                } else {
                    return Ok(None);
                };
                Ok(info.positions.get(&key).map(|p| Value::Int(i64::from(*p))))
            }
            Some(Kind::Int) => Ok(literal::integer_value(s).map(Value::Int)),
            Some(Kind::Real) => Ok(parse_real(s).map(|r| Value::Real(Real::new(r)))),
            Some(Kind::Phys) => {
                if matches!(ty, Ty::Decl(k) if self.lang.of(k) == Some(Lang::Time)) {
                    // T'VALUE of TIME is not locally static (LRM 9.4.2 g).
                    self.global = true;
                }
                let (num, unit) = match s.rsplit_once([' ', '\t']) {
                    Some((n, u)) => (Some(n.trim_end()), u),
                    None => (None, s),
                };
                let Some(units) = info.def.as_ref().and_then(|d| match &d.kind {
                    TypeKind::Physical { units } => Some(units.clone()),
                    _ => None,
                }) else {
                    return Ok(None);
                };
                if !valid_identifier(unit) {
                    return Ok(None);
                }
                let un = Name::new(unit);
                if !units.contains(&un) {
                    return Ok(None);
                }
                let Some(unit_key) = self.unit_key(ty, &un) else {
                    return Ok(None);
                };
                let pos = match self.decl_val(&unit_key) {
                    DeclVal::Unit(Ok(p)) => p,
                    _ => return Err(Stop::NotStatic(Why::Unsupported)),
                };
                let v = match num {
                    None => Some(i128::from(pos)),
                    Some(n) => match literal::physical(n, pos, info.base) {
                        Some(v) => v.ok().map(i128::from),
                        None => return Ok(None),
                    },
                };
                Ok(v.and_then(|v| ops::fit(v, info.base, "'value").ok())
                    .map(Value::Int))
            }
            None => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    // ---------------------------------------------------------------
    // Printing values for messages

    pub(super) fn ty_name(&self, ty: &Ty) -> String {
        match ty {
            Ty::Decl(k) => k.name.to_string(),
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => "?".into(),
        }
    }

    fn scalar_name(&self, s: &Scalar) -> String {
        s.name
            .as_ref()
            .map_or_else(|| self.ty_name(&s.ty), ToString::to_string)
    }

    /// A scalar subtype by its name, or by its type and range when it is
    /// anonymous, as an index subtype `natural range 0 to 3` is.
    pub(super) fn subtype_text(&mut self, s: &Scalar) -> String {
        if let Some(n) = &s.name {
            return n.to_string();
        }
        let ty = self.ty_name(&s.ty);
        match self.show_range(&s.range, &s.ty) {
            Ok(r) => format!("{ty} range {r}"),
            Err(_) => ty,
        }
    }

    fn sub_name(&self, s: &Sub) -> String {
        let name = match s {
            Sub::Scalar(x) => x.name.as_ref(),
            Sub::Array(a) => a.name.as_ref(),
            Sub::Record(r) => r.name.as_ref(),
            Sub::Other(_) => None,
        };
        name.map_or_else(|| self.ty_name(s.ty()), ToString::to_string)
    }

    pub(super) fn show(&mut self, v: &Value, ty: &Ty) -> R<String> {
        let info = self.info(ty)?;
        Ok(match (info.kind, v) {
            (Some(Kind::Enum(_)), Value::Int(i)) => info
                .literals
                .get(*i as usize)
                .map_or_else(|| i.to_string(), |n| n.to_string()),
            (Some(Kind::Phys), Value::Int(i)) => {
                let unit = self.primary_unit(ty).unwrap_or_default();
                format!("{i} {unit}")
            }
            (_, Value::Int(i)) => i.to_string(),
            (_, Value::Real(r)) => format!("{:?}", r.get()),
            _ => "?".into(),
        })
    }

    fn show_num(&mut self, n: Num, ty: &Ty) -> R<String> {
        self.show(&n.value(), ty)
    }

    pub(super) fn show_pos(&mut self, i: i64, ty: Option<&Ty>) -> R<String> {
        match ty {
            Some(t) => self.show(&Value::Int(i), t),
            None => Ok(i.to_string()),
        }
    }

    pub(super) fn show_range(&mut self, r: &Range, ty: &Ty) -> R<String> {
        Ok(format!(
            "{} {} {}",
            self.show_num(r.left, ty)?,
            r.dir.word(),
            self.show_num(r.right, ty)?
        ))
    }
}

/// The range of the base type of an integer type with the range of `s`.
fn integer_base(s: &Scalar) -> (i64, i64) {
    let fits = |n: Num| matches!(n, Num::I(i) if i32::try_from(i).is_ok());
    if fits(s.range.left) && fits(s.range.right) {
        ops::I32
    } else {
        ops::I64
    }
}

/// Whether an index range of an object of the subtype is not known.
fn is_open(s: &Sub) -> bool {
    s.any(|s| matches!(s, Sub::Array(a) if a.bounds.is_none()))
}

/// An attribute that denotes a type or subtype (LRM 16.2.2, 16.2.3).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SubtypeOf {
    /// `'BASE`: the base type of a subtype.
    Base,
    /// `'SUBTYPE`: the subtype of an object.
    Object,
    /// `'ELEMENT`: the element subtype of an array object or subtype.
    Element,
}

impl SubtypeOf {
    fn named(attribute: &str) -> Option<Self> {
        match attribute {
            "base" => Some(Self::Base),
            "subtype" => Some(Self::Object),
            "element" => Some(Self::Element),
            _ => None,
        }
    }
}

/// The index ranges of an array prefix, with the index subtypes.
struct ArrayFacts {
    dims: Vec<Bounds>,
    index: Vec<Scalar>,
}

/// The subtype with the name of the declaration that declares it.
/// Whether the value of a declaration is or contains an access value, a
/// file object or a protected object.
pub(crate) fn holds_object(v: &DeclVal) -> bool {
    matches!(v, DeclVal::Constant(Ok(c)) if c.value.holds_object())
}

/// The value of a declaration as it may be kept. An access value, a file
/// object and a protected object belong to the evaluation that made them,
/// and no constant may be or contain one (LRM 5.3.1, 6.4.2.2); typing
/// reports such a constant (DT0311), so its value defers (`typing`), as
/// does every evaluation that reads it.
pub(crate) fn kept(v: DeclVal) -> DeclVal {
    if holds_object(&v) {
        DeclVal::Constant(Err(Stop::NotStatic(Why::Typing)))
    } else {
        v
    }
}

pub(super) fn named(s: Sub, name: Option<Name>) -> Sub {
    match s {
        Sub::Scalar(mut x) => {
            Arc::make_mut(&mut x).name = name;
            Sub::Scalar(x)
        }
        Sub::Array(a) => {
            let mut a = (*a).clone();
            a.name = name;
            Sub::Array(Arc::new(a))
        }
        Sub::Record(r) => {
            let mut r = (*r).clone();
            r.name = name;
            Sub::Record(Arc::new(r))
        }
        other => other,
    }
}

/// A physical value times or divided by a REAL. LRM 9.2.7 gives the result as
/// Tp'Val(INTEGER(REAL(Tp'Pos(P)) * F)). Read with a 32-bit INTEGER, the
/// same clause's Tp'Val(Tp'Pos(P) * I) would reject `1 ms * 2`, which is not
/// the evident purpose of the equivalence, so the intermediate is taken as
/// exact and only the rounded result is checked against the base range of
/// Tp (see decision 0024).
fn phys_real(op: Arith, p: i64, f: f64, base: (i64, i64)) -> ops::Out<Value> {
    let x = ops::real(op, p as f64, f)?;
    ops::round(x.get(), base)
        .map(Value::Int)
        .map_err(|_| Fault::overflow(op.word()))
}

/// Per declaration of `tree`, why its elaboration depends on more than the
/// elaboration of the design unit that contains it, or None. The
/// declarations of a generate statement body are elaborated once for each
/// block that the condition, choice or range of the generate statement
/// produces, which may be none (LRM 14.5.3); those of a subprogram, its
/// parameters among them, when it is called (14.6 b and c); those of a
/// protected type body when an object of the type is created (14.4.2.5).
/// An error that evaluating such a declaration would find is an error of
/// that elaboration, so analysis leaves it to elaboration.
fn conditional(db: &dyn Db, arena: Arena, tree: &ItemTree) -> Vec<Option<Why>> {
    let n = tree.decls.len();
    match arena {
        Arena::Body(hir::BodyId::Subprogram(..)) => vec![Some(Why::Subprogram); n],
        Arena::Body(hir::BodyId::Process(u, ast)) => {
            vec![
                generated_processes(db, u)
                    .contains(&ast)
                    .then_some(Why::Generate);
                n
            ]
        }
        Arena::Body(hir::BodyId::Concurrent(_)) => vec![None; n],
        Arena::Unit(_) => (0..n)
            .map(|i| {
                let mut r = Some(tree.region_of_decl(DeclId(i as u32)));
                let mut depth = 0;
                while let Some(id) = r
                    && depth < 1024
                {
                    let region = tree.region(id);
                    match &region.owner {
                        hir::Owner::ForGenerate { .. } | hir::Owner::Alternative { .. } => {
                            return Some(Why::Generate);
                        }
                        hir::Owner::Interface(hir::ListKind::Parameter) => {
                            return Some(Why::Subprogram);
                        }
                        hir::Owner::Decl(d) => match &tree.decl(*d).kind {
                            DeclKind::Subprogram { .. } => return Some(Why::Subprogram),
                            DeclKind::Type(hir::TypeKind::ProtectedBody) => {
                                return Some(Why::Protected);
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                    r = region.parent;
                    depth += 1;
                }
                None
            })
            .collect(),
    }
}

/// The processes of a unit's statement part that lie in a generate
/// statement, at any depth of blocks and generates: computed once per
/// unit, as each process body asks for it.
fn generated_processes(
    db: &dyn Db,
    unit: crate::index::UnitSource,
) -> Arc<crate::base::FastSet<crate::index::FileAstId>> {
    generated_processes_query(db, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub(crate) fn generated_processes_query(
    db: &dyn Db,
    file: crate::db::SourceFile,
    unit_ast: crate::index::FileAstId,
) -> Arc<crate::base::FastSet<crate::index::FileAstId>> {
    let unit = crate::index::UnitSource {
        file,
        ast: unit_ast,
    };
    let body = hir::body(db, hir::BodyId::Concurrent(unit));
    let mut out = crate::base::FastSet::default();
    let mut stack: Vec<(hir::StmtId, bool)> = body.top.iter().map(|&s| (s, false)).collect();
    while let Some((s, inside)) = stack.pop() {
        match &body.stmt(s).kind {
            hir::StmtKind::Process { ast } if inside => {
                out.insert(*ast);
            }
            hir::StmtKind::Block { body: b, .. } => stack.extend(b.iter().map(|&x| (x, inside))),
            hir::StmtKind::ForGenerate { body: b, .. } => {
                stack.extend(b.iter().map(|&x| (x, true)));
            }
            hir::StmtKind::IfGenerate { alternatives } => {
                for (_, _, b) in alternatives {
                    stack.extend(b.iter().map(|&x| (x, true)));
                }
            }
            hir::StmtKind::CaseGenerate { alternatives, .. } => {
                for (_, _, b) in alternatives {
                    stack.extend(b.iter().map(|&x| (x, true)));
                }
            }
            _ => {}
        }
    }
    Arc::new(out)
}

fn flip(d: Dir) -> Dir {
    match d {
        Dir::To => Dir::Downto,
        Dir::Downto => Dir::To,
    }
}

fn real_range() -> Range {
    Range {
        left: Num::R(Real::new(f64::MIN)),
        right: Num::R(Real::new(f64::MAX)),
        dir: Dir::To,
    }
}

fn logic_op(name: &str) -> Option<Logic> {
    Some(match name {
        "\"and\"" => Logic::And,
        "\"or\"" => Logic::Or,
        "\"nand\"" => Logic::Nand,
        "\"nor\"" => Logic::Nor,
        "\"xor\"" => Logic::Xor,
        "\"xnor\"" => Logic::Xnor,
        _ => return None,
    })
}

fn logic_word(op: Logic) -> &'static str {
    match op {
        Logic::And => "and",
        Logic::Or => "or",
        Logic::Nand => "nand",
        Logic::Nor => "nor",
        Logic::Xor => "xor",
        Logic::Xnor => "xnor",
    }
}

fn matching_op(name: &str) -> Option<Matching> {
    Some(match name {
        "\"?=\"" => Matching::Eq,
        "\"?/=\"" => Matching::Ne,
        "\"?<\"" => Matching::Lt,
        "\"?<=\"" => Matching::Le,
        "\"?>\"" => Matching::Gt,
        "\"?>=\"" => Matching::Ge,
        _ => return None,
    })
}

fn shift_op(name: &str) -> Option<Shift> {
    Some(match name {
        "\"sll\"" => Shift::Sll,
        "\"srl\"" => Shift::Srl,
        "\"sla\"" => Shift::Sla,
        "\"sra\"" => Shift::Sra,
        "\"rol\"" => Shift::Rol,
        "\"ror\"" => Shift::Ror,
        _ => return None,
    })
}

/// A basic identifier (LRM 15.4.2): a letter, then letters and digits with
/// single underlines between them.
fn valid_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    if !chars.next().is_some_and(|c| c.is_alphabetic()) {
        return false;
    }
    !s.ends_with('_') && !s.contains("__") && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// The value of a decimal real literal with an optional leading sign.
pub(super) fn parse_real(s: &str) -> Option<f64> {
    let t = s.strip_prefix(['-', '+']).unwrap_or(s);
    // A decimal literal with a point; binary64 parsing rounds correctly
    // and gives 0.0 or infinity for any exponent.
    if t.contains('#') || !literal::Abstract::parse(t)?.real {
        return None;
    }
    s.replace('_', "")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// The arithmetic operator a predefined operator name denotes.
fn arith_op(name: &str) -> Option<Arith> {
    match name {
        "\"+\"" => Some(Arith::Add),
        "\"-\"" => Some(Arith::Sub),
        "\"*\"" => Some(Arith::Mul),
        "\"/\"" => Some(Arith::Div),
        "\"mod\"" => Some(Arith::Mod),
        "\"rem\"" => Some(Arith::Rem),
        "\"**\"" => Some(Arith::Pow),
        _ => None,
    }
}

/// The number of scalar elements of `v` if it is an array or a record,
/// counting the elements of composite elements, else 0: the steps an
/// operation that reads or copies it is charged.
pub(super) fn elements(v: &Value) -> u64 {
    match v {
        Value::Array(_) | Value::Record(_) => super::store::scalars(v),
        _ => 0,
    }
}

/// The design unit whose elaboration elaborates declaration `key`: its
/// own, or that of the package instance it is seen through.
fn library_unit(key: &DeclKey) -> Option<crate::index::UnitSource> {
    match &key.instance {
        Some(i) => match &i.container {
            crate::resolve::Container::Decl(k) => library_unit(k),
            _ => None,
        },
        None => match key.arena {
            Arena::Unit(u) => Some(u),
            Arena::Body(_) => None,
        },
    }
}

/// The name of the library package instance of which `i` is one, or in
/// which it is declared.
fn instance_name(db: &dyn Db, i: &crate::resolve::Instance) -> Option<Name> {
    let mut c = &i.container;
    while let crate::resolve::Container::Decl(k) = c {
        match &k.instance {
            Some(i) => c = &i.container,
            None => return Some(k.name.clone()),
        }
    }
    match c {
        crate::resolve::Container::Unit(u) => Some(crate::resolve::unit_id(db, *u)?.primary),
        crate::resolve::Container::Decl(_) => None,
    }
}

/// Where the evaluation of a declaration started; see [`Ev::checkpoint`].
pub(crate) struct Mark {
    issues: usize,
    effects: usize,
    externals: usize,
    home_names: usize,
    alias_reads: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_strings() {
        assert_eq!(parse_real("1.5"), Some(1.5));
        assert_eq!(parse_real("-2.5e-1"), Some(-0.25));
        assert_eq!(parse_real("1"), None);
        assert_eq!(parse_real("1.x"), None);
        assert_eq!(parse_real("-1.7976931348623157e308"), Some(f64::MIN));
        assert_eq!(
            parse_real("0.0e99999999999999999999999999999999999999"),
            Some(0.0)
        );
        assert_eq!(
            parse_real("1.0e99999999999999999999999999999999999999"),
            None
        );
    }
}
