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
mod direct;
pub mod ops;
pub mod subtype;
pub mod value;

pub use subtype::{Kind, Num, Sub};
pub use value::Value;

pub(crate) use direct::Ev;

use crate::db::{Db, Project, SourceFile};
use crate::hir::{BodyKey, DeclId, ExprId};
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
    /// The literal null or an allocator.
    Access,
    /// An expression typing deferred or did not type.
    Typing,
    /// An operation this slice does not evaluate.
    Unsupported,
    /// A declaration that depends on itself.
    Cycle,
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
            Why::Access => "access",
            Why::Typing => "typing",
            Why::Unsupported => "unsupported",
            Why::Cycle => "cycle",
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

/// An offset-free diagnostic of static evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    pub code: &'static str,
    pub expr: ExprId,
    pub message: String,
}

/// The evaluated declarations of an arena, by [`DeclId`], with the
/// diagnostics of evaluating them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ArenaValues {
    pub decls: Vec<DeclVal>,
    pub issues: Vec<Issue>,
}

/// Evaluate the declarations of an arena.
pub fn arena_values(db: &dyn Db, project: Project, arena: Arena) -> Arc<ArenaValues> {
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
    let mut ev = Ev::lazy(db, project, arena);
    let decls = (0..ev.decl_count())
        .map(|i| ev.own_decl(DeclId(i as u32)))
        .collect();
    Arc::new(ArenaValues {
        decls,
        issues: std::mem::take(&mut ev.issues),
    })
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
