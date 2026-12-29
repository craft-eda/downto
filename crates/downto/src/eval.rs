//! Static evaluation (LRM 1076-2008 9.4): values, the kernels of the
//! predefined operations and the direct evaluator in static mode.
//!
//! - [`value`]: [`Value`], the representation of scalar, array and record
//!   values; types travel beside values as evaluated subtypes ([`Sub`]).
//! - [`ops`]: checked arithmetic, comparison, logical, shift, matching and
//!   concatenation kernels, shared by every evaluator.
//! - [`arena_values`]: one query per arena that evaluates the constants,
//!   types, subtypes and physical units its declarations declare. Other
//!   arenas read those values, never re-evaluate them, so an edit inside a
//!   body re-evaluates that body alone, and an error in an initial value
//!   is reported where it is, once.
//!
//! Static mode is pure: generics, signals, variables, deferred constants,
//! function calls and aggregates are not evaluated, and whatever depends on
//! them is deferred with a reason ([`Why`]), never diagnosed.
mod access;
mod aggregate;
#[cfg(test)]
pub(crate) mod agree;
mod alias;
pub mod choices;
mod direct;
mod env;
mod held;
mod home;
mod implicit;
mod instance;
mod instances;
mod interp;
mod intrinsic;
#[cfg(test)]
pub(crate) use intrinsic::in_own_package;
#[cfg(test)]
pub(crate) use intrinsic::table::lookup as intrinsic_of;
mod limits;
mod literal;
mod native;
mod order;
mod packages;
mod place;
#[cfg(test)]
pub(crate) use native::LONGEST as PADDED_LONGEST;
pub mod ops;
mod stmts;
mod store;
pub mod subtype;
pub mod value;

pub use crate::base::Severity;
pub(crate) use alias::{alias_issues, alias_issues_query};
pub(crate) use stmts::{dead_query, statement_issues, statement_issues_query};
pub use store::Effect;
pub use subtype::{Kind, Num, Sub};
pub use value::Value;

#[cfg(test)]
pub(crate) use direct::AHEAD_OFF;
pub(crate) use direct::{Cx, Ev, arena_names_query, generated_processes_query};
#[cfg(test)]
pub(crate) use env::NEVER_GIVE_UP;
pub(crate) use env::{
    Contexts, Env, ExtBind, ExtKey, ExtMap, ExtWhat, GenChoice, HomeName, LibValues, Library,
    Local, LocalObjects, Meter, Need, NeedKind, Part, Target, fill, left_to_elaboration,
    needs_elaboration, needs_instance, waits_for_object,
};
pub(crate) use held::held_query;
pub(crate) use implicit::Implicit;
pub(crate) use instance::{
    Nested, elaborated_instance, generic_depths_query, held_instances_query, instance_info_query,
    instance_issues, instance_values_query, leads_to_query, package_of, same_ty, within_query,
};
pub(crate) use instances::{by_uninstantiated, left_unknown};
pub(crate) use instances::{library_instance_query, library_instances_query};
pub(crate) use interp::{Execution, Reads, Resolver};
pub(crate) use packages::{PackageActual, library_key};
pub(crate) use place::{NameStep, SignalPlace, scalars};

use crate::db::{Db, Project, SourceFile};
use crate::hir::{BodyKey, DeclId, ExprId, StmtId};
use crate::index::FileAstId;
use crate::resolve::Arena;
use std::sync::Arc;

/// Why an expression or declaration is not evaluated in static mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Why {
    /// A call of a declared function: interpreted by a later slice.
    Call,
    /// An aggregate, or an element of a record value.
    Aggregate,
    /// A generic constant, generic type or generate parameter.
    Generic,
    /// A signal, variable, port, file or external name.
    Object,
    /// A deferred constant (LRM 9.4.2 b).
    DeferredConstant,
    /// An alias this slice does not follow.
    Alias,
    /// A declaration seen through a package instance.
    Instance,
    /// An attribute this slice does not evaluate, or of a prefix whose
    /// subtype is not static.
    Attribute,
    /// An expression typing deferred or did not type.
    Typing,
    /// An operation this slice does not evaluate.
    Unsupported,
    /// A declaration that depends on itself.
    Cycle,
    /// A declaration of a generate statement body, elaborated only for the
    /// blocks its condition, choice or range generates (LRM 14.5.3).
    Generate,
    /// A declaration of a subprogram, elaborated only when it is called
    /// (LRM 14.6).
    Subprogram,
    /// A declaration of a protected type body, elaborated when an object of
    /// the type is created (LRM 14.4.2.5).
    Protected,
    /// An interpreted call stopped at a limit of steps, nested calls or
    /// array elements; a warning says which.
    Limit,
    /// A call that reads a declaration or runs a subprogram body that is
    /// elaborated after the declaration being evaluated (LRM 14.4.1,
    /// 14.4.2.1).
    Order,
    /// A call whose writable actuals denote the same object or overlapping
    /// parts of one, or one that the called body also reaches through an
    /// enclosing frame: copy-back order and the passing mechanism decide
    /// the result (LRM 4.2.2.2, notes 1 and 2).
    Overlap,
    /// An access value that designates an object DEALLOCATE has returned:
    /// the text gives such storage no value and does not make its use an
    /// error (LRM 5.4.3).
    Dangling,
    /// A file whose logical name the host associated with no file (LRM
    /// 6.4.2.5), a file object declared outside the call, or a file
    /// operation this slice does not evaluate.
    File,
    /// An external name, whose object elaboration binds in the design
    /// hierarchy (LRM 8.7).
    External,
    /// A declaration of a package instance declared in a subprogram with
    /// actuals that depend on the call: the instance is elaborated by each
    /// call (LRM 14.6), which evaluation does not do.
    Local,
    /// A declaration of a package instance that leads to an instance of the
    /// package it is declared in: the instances have no end (LRM 4.9).
    Endless,
    /// A declaration of a library unit whose static evaluation leads back
    /// to that unit through the bodies it calls: the elaboration of the
    /// library packages gives it its value (LRM 14.2).
    Parts,
    /// While library packages are elaborated, a read or call that needs a
    /// part not elaborated yet, or a value an earlier statement left
    /// unknown for that reason: the declaration being elaborated is
    /// evaluated again once the part is (LRM 14.2).
    Need,
}

impl Why {
    pub fn word(self) -> &'static str {
        match self {
            Why::Call => "call",
            Why::Aggregate => "aggregate",
            Why::Generic => "generic",
            Why::Object => "object",
            Why::DeferredConstant => "deferred-constant",
            Why::Alias => "alias",
            Why::Instance => "instance",
            Why::Attribute => "attribute",
            Why::Typing => "typing",
            Why::Unsupported => "unsupported",
            Why::Cycle => "cycle",
            Why::Generate => "generate",
            Why::Subprogram => "subprogram",
            Why::Protected => "protected",
            Why::Limit => "limit",
            Why::Order => "order",
            Why::Overlap => "overlap",
            Why::File => "file",
            Why::Dangling => "dangling",
            Why::Local => "local-instance",
            Why::Endless => "endless-instance",
            Why::Parts => "package-cycle",
            Why::External => "external",
            Why::Need => "need",
        }
    }
}

/// Why evaluation stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stop {
    /// The expression is not static in this slice.
    NotStatic(Why),
    /// Evaluation failed and the failure has been reported, here or in
    /// the arena that declares what failed.
    Failed,
}

/// The value of a constant and the subtype it has: its declared subtype,
/// or for an unconstrained array subtype the index ranges of its value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Const {
    pub value: Value,
    pub sub: Sub,
    /// Globally but not locally static (LRM 9.4.2, 9.4.3).
    pub global: bool,
}

/// What evaluation computed for one declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum DeclVal {
    /// A declaration evaluation has nothing to compute for.
    #[default]
    None,
    /// A constant, or an object alias.
    Constant(Result<Const, Stop>),
    /// The first subtype of a type, or a subtype.
    Subtype(Result<Sub, Stop>),
    /// The subtype of a signal, variable, port, generic or a constant
    /// without an initial value.
    Object(Result<Sub, Stop>),
    /// The position number of a physical unit.
    Unit(Result<i64, Stop>),
    /// Not evaluated at all, as a deferred constant.
    Deferred(Why),
}

/// A place in an arena: an expression, a statement of a body, a
/// configuration item of a configuration declaration, at its block or
/// component specification, where elaboration reports a fault of the item,
/// or a declaration of a design unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Loc {
    Expr(ExprId),
    Stmt(StmtId),
    Region(crate::hir::RegionId),
    Decl(crate::hir::DeclId),
}

/// An offset-free diagnostic of static evaluation, at an expression of the
/// arena evaluated. A failure inside an interpreted call is placed at the
/// call, with `related` the place in the body where it happened.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    pub code: &'static str,
    /// An error, or a warning for a report that leaves the design legal.
    pub severity: Severity,
    pub expr: ExprId,
    pub message: String,
    pub related: Option<(Arena, Loc)>,
}

/// The evaluated declarations of an arena, by [`DeclId`], with the
/// diagnostics of evaluating them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ArenaValues {
    pub decls: Vec<DeclVal>,
    /// Per declaration, whether it is a type or subtype that is not
    /// locally static because evaluating it met a globally static part.
    pub global_subtypes: Vec<bool>,
    pub issues: Vec<Issue>,
    /// For an array type or subtype that is deferred only because of its
    /// element subtype, its index ranges, for display; the element is
    /// left opaque.
    pub shapes: Vec<(DeclId, Sub)>,
    /// The effects of evaluating each declaration that has any, such as
    /// lines written to OUTPUT by a called function, in the order they
    /// happened; recorded, never performed.
    pub effects: Vec<(DeclId, Arc<[Effect]>)>,
}

/// Evaluate the declarations of an arena.
pub fn arena_values(db: &dyn Db, project: Project, arena: Arena) -> Arc<ArenaValues> {
    order::before(db, project, || order::Step::Arena(arena));
    let (file, ast, key) = crate::infer::split(arena);
    arena_values_query(db, project, file, ast, key)
}

#[salsa::tracked(returns(clone), cycle_result = arena_values_cycle)]
pub fn arena_values_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<ArenaValues> {
    db.note_execution("arena_values");
    let arena = join(file, unit_ast, key);
    let _active = order::Active::enter(order::Step::Arena(arena));
    let mut ev = Ev::lazy(db, project, arena);
    let decls: Vec<DeclVal> = (0..ev.decl_count())
        .map(|i| ev.own_decl(DeclId(i as u32)))
        .collect();
    let mut shapes = Vec::new();
    let mut shaper: Option<Ev> = None;
    for (i, v) in decls.iter().enumerate() {
        if !matches!(v, DeclVal::Subtype(Err(Stop::NotStatic(_)))) {
            continue;
        }
        let s = shaper.get_or_insert_with(|| {
            let mut s = Ev::lazy(db, project, arena);
            s.shape = true;
            s
        });
        let d = DeclId(i as u32);
        if let DeclVal::Subtype(Ok(a @ Sub::Array(_))) = s.own_decl(d) {
            shapes.push((d, a));
        }
    }
    let mut issues = std::mem::take(&mut ev.issues);
    if issues.iter().any(|i| i.severity == Severity::Error) {
        issues = of_generic_packages(db, project, arena, issues);
    }
    issues.extend(limits::typing_limits(db, project, arena));
    order::evaluated(db, order::Step::Arena(arena));
    Arc::new(ArenaValues {
        decls,
        global_subtypes: std::mem::take(&mut ev.global_subtypes),
        issues,
        shapes,
        effects: std::mem::take(&mut ev.effects),
    })
}

/// The issues found in evaluating `arena`, with those of declarations of
/// uninstantiated packages as warnings: the elaboration of such a package
/// makes only its name available, and its declarations are elaborated with
/// each instance, where the error is reported (LRM 14.4.2.9).
fn of_generic_packages(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    issues: Vec<Issue>,
) -> Vec<Issue> {
    if matches!(arena, Arena::Unit(u) if packages::generic_unit(db, project, u)) {
        return issues.into_iter().map(unless_instantiated).collect();
    }
    let nested = instance::InNested::of(db, project, arena);
    let mut ev = Ev::lazy(db, project, arena);
    let n = ev.decl_count();
    if !(0..n).any(|i| nested.has(i)) {
        return issues;
    }
    // The others first, so that what is found after them belongs to a
    // generic package.
    for i in (0..n).filter(|&i| !nested.has(i)) {
        let _ = ev.own_decl(DeclId(i as u32));
    }
    let mut out = std::mem::take(&mut ev.issues);
    for i in (0..n).filter(|&i| nested.has(i)) {
        let _ = ev.own_decl(DeclId(i as u32));
    }
    out.extend(
        std::mem::take(&mut ev.issues)
            .into_iter()
            .map(unless_instantiated),
    );
    out
}

/// `issue`, met in a declaration of a generic package, where that package is
/// declared: only the elaboration of an instance elaborates the declaration
/// (LRM 14.4.2.9), and the instance reports the error.
fn unless_instantiated(issue: Issue) -> Issue {
    match issue.severity {
        Severity::Error => Issue {
            severity: Severity::Warning,
            message: format!(
                "{}; each instance of the generic package that declares this has this error (LRM \
                 14.4.2.9)",
                issue.message
            ),
            ..issue
        },
        _ => issue,
    }
}

/// The value of the declaration `d` of an arena by itself, for an evaluation
/// that the evaluation of the whole arena may need.
#[salsa::tracked(returns(clone), cycle_result = decl_alone_cycle)]
pub(crate) fn decl_alone_query(
    db: &dyn Db,
    project: Project,
    key: crate::resolve::DeclKey,
) -> DeclVal {
    let (file, ast, k) = crate::infer::split(key.arena);
    let table = crate::resolve::table_query(db, file, ast, k);
    match table.find(&key) {
        Some(d) => Ev::lazy(db, project, key.arena).own_decl(d),
        None => DeclVal::Deferred(Why::Typing),
    }
}

fn decl_alone_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _key: crate::resolve::DeclKey,
) -> DeclVal {
    DeclVal::Deferred(Why::Cycle)
}

fn arena_values_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _file: SourceFile,
    _unit_ast: FileAstId,
    _key: Option<BodyKey>,
) -> Arc<ArenaValues> {
    Arc::default()
}

fn join(file: SourceFile, unit: FileAstId, key: Option<BodyKey>) -> Arena {
    use crate::hir::BodyId;
    use crate::index::UnitSource;
    let u = UnitSource { file, ast: unit };
    match key {
        None => Arena::Unit(u),
        Some(BodyKey::Concurrent) => Arena::Body(BodyId::Concurrent(u)),
        Some(BodyKey::Process(a)) => Arena::Body(BodyId::Process(u, a)),
        Some(BodyKey::Subprogram(a)) => Arena::Body(BodyId::Subprogram(u, a)),
    }
}

/// The source text of the abstract literal of every physical literal with
/// a point in an arena, such as `0.15` in `0.15 nm`, by expression. The
/// literal's value is taken from its digits, not from binary64, so a
/// literal of any length is floored exactly (LRM 5.2.4.1). An edit that
/// moves the literals without changing them leaves the result equal, so
/// [`arena_values`] is not evaluated again.
pub(crate) fn real_literals(db: &dyn Db, arena: Arena) -> Arc<[(ExprId, Arc<str>)]> {
    let (file, ast, key) = crate::infer::split(arena);
    real_literals_query(db, file, ast, key)
}

#[salsa::tracked(returns(clone))]
pub fn real_literals_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<[(ExprId, Arc<str>)]> {
    use crate::hir::{self, Expr, Literal};
    db.note_execution("real_literals");
    let (exprs, map) = match join(file, unit_ast, key) {
        Arena::Unit(u) => {
            let (x, m) = hir::decl_exprs_with_source_map(db, u);
            (x.exprs.clone(), m)
        }
        Arena::Body(b) => {
            let (x, m) = hir::body_with_source_map(db, b);
            (x.exprs.clone(), m)
        }
    };
    let text = file.text(db);
    let mut out = Vec::new();
    for (i, e) in exprs.iter().enumerate() {
        let Expr::Physical {
            value: Literal::Real(_),
            ..
        } = e
        else {
            continue;
        };
        let id = ExprId(i as u32);
        let Some((start, end, _)) = map.expr_node(id) else {
            continue;
        };
        let Some(node) = text.get(start..end) else {
            continue;
        };
        // The abstract literal ends at the separator before the unit name.
        // Text that is no abstract literal leaves the binary64 value.
        let lit: String = node.chars().take_while(|c| !c.is_whitespace()).collect();
        out.push((id, Arc::from(lit.as_str())));
    }
    out.into()
}

/// Whether evaluation left a declaration unevaluated.
pub(crate) fn deferred(v: &DeclVal) -> bool {
    matches!(
        v,
        DeclVal::Deferred(_)
            | DeclVal::Constant(Err(Stop::NotStatic(_)))
            | DeclVal::Subtype(Err(Stop::NotStatic(_)))
            | DeclVal::Object(Err(Stop::NotStatic(_)))
            | DeclVal::Unit(Err(Stop::NotStatic(_)))
    )
}

/// Whether evaluation gave a declaration no value, left or failed.
pub(crate) fn unknown(v: &DeclVal) -> bool {
    deferred(v)
        || matches!(
            v,
            DeclVal::Constant(Err(Stop::Failed))
                | DeclVal::Subtype(Err(Stop::Failed))
                | DeclVal::Object(Err(Stop::Failed))
                | DeclVal::Unit(Err(Stop::Failed))
        )
}

/// Whether the expressions of an arena hold an external name (LRM 8.7),
/// whose object elaboration binds.
pub fn arena_externals(db: &dyn Db, arena: Arena) -> bool {
    let (file, ast, key) = crate::infer::split(arena);
    *arena_externals_query(db, file, ast, key)
}

/// Whether evaluating the declarations of an arena may read an external
/// name: some arena of the project holds one, the arena itself or another
/// whose subprograms it may call. The bundled libraries hold none.
pub fn reaches_externals(db: &dyn Db, project: Project, _arena: Arena) -> bool {
    *project_externals_query(db, project)
}

/// Whether any arena of the project outside the bundled libraries holds an
/// external name.
#[salsa::tracked]
pub fn project_externals_query(db: &dyn Db, project: Project) -> bool {
    project.files(db).iter().any(|&file| {
        // An external name starts with `<<`: a file without the two
        // characters holds none, and its expressions are not scanned.
        !matches!(file.origin(db), crate::db::Origin::Bundled(_))
            && file.text(db).contains("<<")
            && crate::index::file_units(db, file).units().iter().any(|s| {
                let u = crate::index::UnitSource { file, ast: s.ast };
                unit_arenas(db, u)
                    .into_iter()
                    .any(|a| arena_externals(db, a))
            })
    })
}

/// The arena of `unit`, then each of its bodies, the bodies nested in a
/// body after it.
pub(crate) fn unit_arenas(db: &dyn Db, unit: crate::index::UnitSource) -> Vec<Arena> {
    fn walk(
        db: &dyn Db,
        unit: crate::index::UnitSource,
        b: crate::hir::BodyId,
        out: &mut Vec<Arena>,
        depth: u32,
    ) {
        out.push(Arena::Body(b));
        if depth > 256 {
            return;
        }
        let body = crate::hir::body(db, b);
        for n in crate::hir::nested_bodies(&body, unit) {
            walk(db, unit, n, out, depth + 1);
        }
    }
    let mut out = vec![Arena::Unit(unit)];
    for &b in crate::hir::bodies(db, unit).iter() {
        walk(db, unit, b, &mut out, 0);
    }
    out
}

#[salsa::tracked]
pub fn arena_externals_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> bool {
    let arena = crate::infer::join(file, unit_ast, key);
    let external = |e: &crate::hir::Expr| matches!(e, crate::hir::Expr::External { .. });
    match arena {
        Arena::Unit(u) => crate::hir::decl_exprs(db, u).exprs.iter().any(external),
        Arena::Body(b) => crate::hir::body(db, b).exprs.iter().any(external),
    }
}

/// Whether static evaluation left a declaration of package declaration or
/// body `unit` without a value because it reads a deferred constant (LRM
/// 4.8). The package instances it declares are elaborated apart
/// ([`instances`]).
pub(crate) fn waits_for_deferred(
    db: &dyn Db,
    project: Project,
    unit: crate::index::UnitSource,
) -> bool {
    let waits = |v: &DeclVal| {
        matches!(
            v,
            DeclVal::Constant(Err(Stop::NotStatic(Why::DeferredConstant)))
                | DeclVal::Subtype(Err(Stop::NotStatic(Why::DeferredConstant)))
                | DeclVal::Object(Err(Stop::NotStatic(Why::DeferredConstant)))
        )
    };
    arena_values(db, project, Arena::Unit(unit))
        .decls
        .iter()
        .any(waits)
}

/// Whether static evaluation gave the declarations of `unit` no values
/// because evaluating one of them leads back to `unit`, or gave one of them
/// none because it reads a library package instance on such a cycle.
pub(crate) fn on_static_cycle(
    db: &dyn Db,
    project: Project,
    unit: crate::index::UnitSource,
) -> bool {
    let values = arena_values(db, project, Arena::Unit(unit));
    let parts = |s: &Stop| *s == Stop::NotStatic(Why::Parts);
    values.decls.is_empty() && !crate::hir::item_tree(db, unit).decls.is_empty()
        || values.decls.iter().any(|v| match v {
            DeclVal::Constant(Err(s)) | DeclVal::Subtype(Err(s)) | DeclVal::Object(Err(s)) => {
                parts(s)
            }
            _ => false,
        })
}

/// The full declaration of the deferred constant `key` of a package: the
/// constant of the same simple name declared immediately in the body of
/// that package (LRM 4.8), which is a package body unit, or declared in
/// the declarative region of the package or in the body of the package
/// that declares it. Elaboration of the body elaborates it, so a read
/// after that has its value (LRM 14.2, 14.4.2.9).
#[salsa::tracked(returns(clone))]
pub fn deferred_full_query(
    db: &dyn Db,
    project: Project,
    key: crate::resolve::DeclKey,
) -> Option<(Arena, DeclId)> {
    use crate::index::{Expect, UnitKind, UnitLookup};
    if key.instance.is_some() {
        return None;
    }
    let find = |arena: Arena| {
        let (file, ast, body) = crate::infer::split(arena);
        crate::ir::full_constants_query(db, file, ast, body)
            .get(&(key.region.clone(), key.name.clone()))
            .map(|d| (arena, *d))
    };
    if let Some(found) = find(key.arena) {
        return Some(found);
    }
    let Arena::Unit(u) = key.arena else {
        return None;
    };
    let id = crate::resolve::unit_id(db, u)?;
    if id.kind != UnitKind::Package {
        return None;
    }
    match crate::index::lookup_unit(
        db,
        project,
        id.library,
        Expect::PackageBody,
        id.primary,
        None,
    ) {
        UnitLookup::Found(_, body) => find(Arena::Unit(body)),
        _ => None,
    }
}
