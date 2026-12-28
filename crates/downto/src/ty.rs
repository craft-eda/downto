//! Types: the type of every declaration, subtypes with their unevaluated
//! constraints, language items and the predefined operations of each type
//! (LRM 1076-2008 clauses 5, 6 and 9.2).
//!
//! - [`decl_type`] gives the type of one declaration: a type definition, a
//!   subtype, the subtype of an object, a subprogram profile, the type of a
//!   literal or unit, or what an alias denotes. A declaration of another
//!   unit is typed from that unit's item tree, declaration expressions and
//!   name resolution only, never from bodies, and each declaration is its
//!   own query, so a unit depends on the declarations it names and not on
//!   the rest of their unit.
//! - [`arena_types`] types every declaration of a unit's item tree or of a
//!   body's local declarations, with the diagnostics of doing so.
//! - [`implicit_ops`] lists the operations a type declaration implicitly
//!   declares, by the class of the type and, for arrays, of the element.
//! - [`lang_items`] finds the declarations of STD.STANDARD and
//!   IEEE.STD_LOGIC_1164 the language gives meaning to, by declaration.
//! - [`hide_by_profile`] and [`overloads_at`] decide which candidates of an
//!   overload set stay visible once profiles are known (LRM 12.3, 12.4).
//! - [`narrowed`] applies that to every candidate set name resolution gives,
//!   and [`bind_report`] reports resolution so narrowed.
//!
//! A type is identified by its declaration and the package instance it is
//! seen through ([`Ty`]). Constraints keep their shape; their expressions
//! are neither typed nor evaluated here.
mod arena;
mod element;
mod generic;
mod hiding;
mod implicit;
mod lang;
mod model;
mod narrow;
mod report;
mod shape;
mod slice;

pub use arena::{
    ArenaIndex, ArenaTypes, At, Issue, alias_operation_query, arena_index_query, arena_types,
    arena_types_query, decl_type, decl_type_query, operator_signature_query, type_def,
};
pub use element::{
    constrains_field, constrains_something, element_subtype, field_subtype, fully_constrained,
    merge as merge_constraint, unconstrained,
};
pub use generic::{
    Actual, Associating, Formal, InstanceTypes, Uninstantiated, classless_generic, formal_type,
    generics, instance_types, instance_types_query, instantiated_subprogram,
    interface_map_mismatch, interface_package, is_uninstantiated_subprogram, mapped_type,
    same_package, type_actual,
};
pub(crate) use generic::{Subst, mapped_actual, seen_overload};
pub use hiding::{Entry, Hidden, Overloads, hide_by_profile, hide_by_profile_query, overloads_at};
pub(crate) use implicit::with_universal;
pub use implicit::{implicit_ops, implicit_ops_query, implicit_type, op_profile};
pub use lang::{Lang, LangItems, lang_items_query};
pub use model::{
    AliasTy, Candidate, Class, ConstraintShape, DeclTy, ImplicitOp, Index, OpParam, Overload,
    Param, Profile, ResolutionInd, Signature, Subtype, Ty, TypeDef, TypeKind, Untyped, Visibility,
};
pub use narrow::{bind_report, narrowed, narrowed_query, unit_bind_report, unit_bind_report_query};
pub(crate) use report::units_in_order;
pub use report::{
    TypeMetrics, TypesReport, TypesUnit, decl_line, implicit_line, report, unit_diagnostics,
};
pub(crate) use shape::{
    Associated, Shape, association, decl_kind, generic_map, named_formal, shape, unknown_formal,
};

use crate::db::{Db, Project};
use std::sync::Arc;

/// The language items of a project.
pub fn lang_items(db: &dyn Db, project: Project) -> Arc<LangItems> {
    lang_items_query(db, project)
}

/// Diagnostic codes of typing. DT0300 to DT0307 keep the meanings of the
/// binding prototype.
pub mod code {
    /// A name used as a type mark denotes no type or subtype: an alias of
    /// an object or subprogram.
    pub const NOT_A_TYPE: &str = "DT0301";
    /// An incomplete type used before its full declaration other than as
    /// the designated type of an access type.
    pub const CIRCULAR: &str = "DT0306";
    /// A type mark denotes a type of a class its place does not admit: a
    /// non-discrete index, a file or protected element or designated type,
    /// a file of an access, file, protected, generic or multidimensional
    /// type or of one with elements that are not fully constrained.
    pub const WRONG_CLASS: &str = "DT0308";
    /// A constraint the constrained type does not take.
    pub const CONSTRAINT: &str = "DT0309";
    /// A resolution function or resolution indication that does not fit
    /// the resolved subtype.
    pub const RESOLUTION: &str = "DT0310";
    /// An object whose class its type does not admit.
    pub const OBJECT_CLASS: &str = "DT0311";
    /// Range type bounds that are not both integer or both floating, or a
    /// physical type with floating bounds.
    pub const BOUNDS: &str = "DT0312";
    /// An alias whose subtype or signature does not fit what it names.
    pub const ALIAS: &str = "DT0313";
    /// A secondary physical unit defined by a unit of another type, or by a
    /// multiple that is not an integer literal.
    pub const UNIT: &str = "DT0314";
}
