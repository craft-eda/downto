//! Expression typing and overload resolution (LRM 1076-2008 9.3 and 12.5).
//!
//! - [`infer_arena`] types every expression of an arena: the declarations
//!   of a unit, or the local declarations and statements of one body. It
//!   is one query per arena, never per expression. It reads the arena's
//!   own expressions and name resolution, and other units only through
//!   [`crate::ty::decl_type`] and the overload sets of name resolution, so
//!   an edit inside a body or an initial value of one unit retypes that
//!   arena alone.
//! - [`report`] adds the typed expressions, their diagnostics and counts to
//!   the report of the type stage.
//!
//! Each expression gets a [`Fact`]: its type in context with the overload
//! or interpretation chosen, a [`Deferral`] naming the later slice that
//! types it, or an error. Most attributes, the actuals of port maps and of
//! the generic maps of components, entities and blocks, protected method
//! calls and generic types without an actual are deferred, counted and
//! never diagnosed. The generic maps of package and subprogram
//! instantiations are checked against their generic lists (`generic`).
mod aggregate;
mod attr;
mod engine;
mod generic;
mod model;
mod report;
mod walk;

#[cfg(test)]
pub(crate) use engine::contagion;
pub use model::{ExprMetrics, Fact, Inferred, Typed, Via};
pub use report::{ExprsReport, ExprsUnit, report};

use crate::db::{Db, Project, SourceFile};
use crate::hir::{self, BodyId, BodyKey, ExprId};
use crate::index::{FileAstId, UnitSource};
use crate::resolve::{Arena, Res, Site, table_query};
use engine::{Engine, Src};
use std::collections::HashMap;
use std::sync::Arc;

/// Diagnostic codes of expression typing. DT0302 and DT0305 keep the
/// meanings of the binding prototype.
pub mod code {
    /// An expression whose type is not the type its context requires.
    pub const MISMATCH: &str = "DT0302";
    /// More than one interpretation of a name, call or operator fits its
    /// context.
    pub const AMBIGUOUS: &str = "DT0305";
    /// No visible subprogram or operator of the name accepts the
    /// arguments or operands.
    pub const NO_OVERLOAD: &str = "DT0315";
    /// A selected name whose prefix is a record value without an element of
    /// that name.
    pub const NO_ELEMENT: &str = "DT0316";
    /// A type conversion between types that are not closely related.
    pub const CONVERSION: &str = "DT0317";
    /// A character or string literal with a character that is not a
    /// literal of the required type.
    pub const LITERAL: &str = "DT0318";
    /// An actual of a generic map that does not fit its formal: a type
    /// formal given no type or subtype, a subprogram formal given, or
    /// defaulting by `is <>` to, no subprogram of a conforming profile, a
    /// package formal given no instance of its package; or an interface
    /// subprogram default of no conforming profile.
    pub const GENERIC_ACTUAL: &str = "DT0350";
    /// A formal generic with neither an actual nor a default.
    pub const MISSING_ACTUAL: &str = "DT0351";
    /// A formal generic associated more than once, or more positional
    /// actuals than generics.
    pub const ASSOCIATION: &str = "DT0352";
    /// A call of an uninstantiated subprogram outside its own body.
    pub const UNINSTANTIATED_CALL: &str = "DT0353";
    /// An instantiation naming a package or subprogram that is not
    /// uninstantiated.
    pub const NOT_UNINSTANTIATED: &str = "DT0354";
    /// An aggregate that breaks the rules of its associations or choices.
    pub const AGGREGATE: &str = "DT0319";
    /// An allocator whose subtype indication breaks the rules of allocators.
    pub const ALLOCATOR: &str = "DT0320";
    /// An assignment whose target is an aggregate that breaks the rules of
    /// aggregate targets.
    pub const TARGET: &str = "DT0321";
}

pub(crate) fn split(arena: Arena) -> (SourceFile, FileAstId, Option<BodyKey>) {
    match arena {
        Arena::Unit(u) => (u.file, u.ast, None),
        Arena::Body(b) => match b {
            BodyId::Concurrent(u) => (u.file, u.ast, Some(BodyKey::Concurrent)),
            BodyId::Process(u, a) => (u.file, u.ast, Some(BodyKey::Process(a))),
            BodyId::Subprogram(u, a) => (u.file, u.ast, Some(BodyKey::Subprogram(a))),
        },
    }
}

fn join(file: SourceFile, unit: FileAstId, key: Option<BodyKey>) -> Arena {
    let u = UnitSource { file, ast: unit };
    match key {
        None => Arena::Unit(u),
        Some(BodyKey::Concurrent) => Arena::Body(BodyId::Concurrent(u)),
        Some(BodyKey::Process(a)) => Arena::Body(BodyId::Process(u, a)),
        Some(BodyKey::Subprogram(a)) => Arena::Body(BodyId::Subprogram(u, a)),
    }
}

/// The typing of every expression of an arena.
pub fn infer_arena(db: &dyn Db, project: Project, arena: Arena) -> Arc<Inferred> {
    let (file, ast, key) = split(arena);
    infer_arena_query(db, project, file, ast, key)
}

#[salsa::tracked(returns(clone), cycle_result = infer_arena_cycle)]
pub fn infer_arena_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<Inferred> {
    db.note_execution("infer_arena");
    let arena = join(file, unit_ast, key);
    Arc::new(run(db, project, arena, |_| {}).out)
}

/// Type every expression of an arena with an engine `prepare` sets up.
fn run<'a>(
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    prepare: impl FnOnce(&mut Engine<'a>),
) -> Engine<'a> {
    let (file, unit_ast, key) = split(arena);
    // The resolution narrowed by profile: candidates hidden at the place
    // are gone already.
    let resolved = crate::ty::narrowed(db, project, arena);
    let mut res: HashMap<ExprId, Res> = HashMap::new();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
        }
    }
    let table = table_query(db, file, unit_ast, key);
    let types = crate::ty::arena_types(db, project, arena);
    match arena {
        Arena::Unit(u) => {
            let tree = hir::item_tree(db, u);
            let src = Src::Unit(hir::decl_exprs(db, u));
            let mut e = Engine::new(db, project, arena, src, res, table);
            prepare(&mut e);
            e.declarations(&tree, &types.decls);
            e
        }
        Arena::Body(b) => {
            let body = hir::body(db, b);
            let src = Src::Body(body.clone());
            let mut e = Engine::new(db, project, arena, src, res, table);
            prepare(&mut e);
            e.declarations(&body.locals, &types.decls);
            e.body(b, &body);
            e
        }
    }
}

fn infer_arena_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _file: SourceFile,
    _unit_ast: FileAstId,
    _key: Option<BodyKey>,
) -> Arc<Inferred> {
    Arc::default()
}
