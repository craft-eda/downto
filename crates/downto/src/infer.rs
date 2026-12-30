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
//! types it, or an error. Some attributes, the maps of configuration
//! instances and configuration specifications, protected method calls and
//! generic types without an actual are deferred, counted and never
//! diagnosed. The generic maps of package and subprogram instantiations
//! are checked against their generic lists (`generic`), and the generic and
//! port maps of component instances, entity instances and blocks against
//! their interface lists (`conc`).
mod access;
mod aggregate;
mod attr;
mod conc;
mod config;
mod defaults;
pub(crate) use attr::alias_targets_query;
mod effects;
mod engine;
mod formal;
mod generic;
mod incomplete;
mod indexes;
mod model;
mod protected;
mod report;
mod static_rules;
mod staticness;
mod stmt;
mod strict;
mod walk;

pub(crate) use static_rules::static_rules;
pub use static_rules::static_rules_query;
pub use staticness::{attribute_value_query, specified_query};
pub use staticness::{stat_decl_ext_query, stat_decl_lit_query, stat_decl_step_query};
pub use staticness::{stat_decl_followed_query, stat_decl_shared_query};
pub use strict::strict_static_query;

pub(crate) use crate::resolve::is_standard_foreign;
pub use effects::{
    call_rules_query, calls_query, effects_query, own_effects_query, procedure_body_query,
    recursions_query,
};
pub(crate) use engine::children as expr_children;
pub(crate) use engine::{MAX_DEPTH, MAX_PREFIX_DEPTH};
#[cfg(test)]
pub(crate) use engine::{contagion, stack};
pub use model::{Deferral, ExprMetrics, Fact, Inferred, Typed, Via};
pub(crate) use report::arenas;
pub(crate) use report::report_with;
pub use report::{ExprsReport, ExprsUnit, report, unit_diagnostics};
pub(crate) use staticness::instance_static_query;
pub(crate) use staticness::{Classes, Static as StaticClass};
#[cfg(test)]
pub(crate) use staticness::{Static, agree as static_agree, arena_static};
pub(crate) use staticness::{Statics, static_package};
pub use staticness::{report as static_report, stat_cycles_query, stat_decl_query, stat_res_query};
pub(crate) use stmt::{
    Denotes, ObjClass, Origin, decl_denotes, external as external_denotes, reads_prefix,
};
pub use stmt::{alias_query, alias_res_query};

use crate::base::FastMap;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{self, BodyId, BodyKey, ExprId};
use crate::index::{FileAstId, UnitSource};
use crate::resolve::{Arena, Res, Site, table_query};
use engine::{Engine, Src};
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
    /// The operand of a type conversion is a literal without a type of its
    /// own, an aggregate or an allocator.
    pub const OPERAND: &str = "DT0323";
    /// A character or string literal with a character that is not a
    /// literal of the required type.
    pub const LITERAL: &str = "DT0318";
    /// A predefined attribute applied to a prefix or with a parameter it is
    /// not defined for, or a user-defined attribute of an element or slice
    /// (LRM 8.6, 16.2).
    pub const ATTRIBUTE: &str = "DT0330";
    /// An attribute specification that decorates a named entity twice,
    /// follows an `others` or `all` specification of its attribute and
    /// class, is placed outside the declarative part of the entity, or
    /// whose signature matches no subprogram or literal (LRM 7.2).
    pub const SPECIFICATION: &str = "DT0331";
    /// A group whose constituents do not fit its template, or a template
    /// with a box before its last entry (LRM 6.9, 6.10).
    pub const GROUP: &str = "DT0332";
    /// An alias of a label, loop or generate parameter, a character
    /// literal alias of no enumeration literal, an operator alias of no
    /// function, an alias of an external name with a subtype indication,
    /// or an object alias whose name is not a static name (LRM 6.6.1,
    /// 6.6.2, 8.1).
    pub const ALIAS: &str = "DT0333";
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
    /// The target of an assignment, force or release that does not denote
    /// an object of the class the statement assigns: a signal for `<=`, a
    /// variable not of a protected type for `:=` (LRM 10.5.2.1, 10.6.2.1).
    pub const ASSIGNMENT_TARGET: &str = "DT0335";
    /// An assignment whose target is an aggregate that breaks the rules of
    /// aggregate targets.
    pub const TARGET: &str = "DT0321";
    /// An update of an interface object its mode does not allow (LRM
    /// 6.5.2, 10.5.2.1).
    pub const MODE: &str = "DT0336";
    /// A signal driven from a procedure declared outside a process that is
    /// not one of its parameters (LRM 10.5.2.2).
    pub const DRIVER: &str = "DT0337";
    /// A wait statement, or a call of a procedure that waits, where no wait
    /// statement may stand (LRM 10.2, 11.3).
    pub const WAIT: &str = "DT0338";
    /// A return statement that does not fit where it stands (LRM 10.13).
    pub const RETURN: &str = "DT0339";
    /// A name in a sensitivity list that is not a signal that can be read
    /// (LRM 10.2, 11.3).
    pub const SENSITIVITY: &str = "DT0340";
    /// An actual of a procedure call of another class than its formal
    /// (LRM 4.2.2.1), or not a static name for a signal formal (LRM
    /// 4.2.2.3).
    pub const ACTUAL: &str = "DT0341";
    /// A pure function that references a signal, variable or file declared
    /// outside it, or calls an impure function (LRM 4.3).
    pub const PURITY: &str = "DT0342";
    /// A case selector of a type a case statement cannot select on (LRM
    /// 10.9).
    pub const SELECTOR: &str = "DT0343";
    /// A null waveform element for a signal that is not guarded (LRM
    /// 10.5.2.2).
    pub const NULL_WAVEFORM: &str = "DT0344";
    /// A read of a signal parameter of mode out or an object of mode
    /// linkage (LRM 6.5.2).
    pub const READ: &str = "DT0345";
    /// An actual of a port of a form its mode does not allow: an
    /// expression, or a name that is not a static signal name, for a port
    /// not of mode in (LRM 6.5.6.3, 6.5.7.3).
    pub const PORT_ACTUAL: &str = "DT0365";
    /// A port as the actual of a formal port whose mode does not admit the
    /// actual's mode (LRM 6.5.6.3 a to e).
    pub const PORT_MODE: &str = "DT0366";
    /// A formal port without an actual that needs one: of mode in without
    /// a default, of an unconstrained composite type, or with some
    /// subelements associated and others not (LRM 6.5.6.3, 6.5.7.1).
    pub const MISSING_PORT: &str = "DT0367";
    /// An association of a form its formal does not allow: a conversion in
    /// the formal part of a formal of mode in or with an `open` actual,
    /// `inertial` outside a port map, or `open` for a formal associated
    /// individually (LRM 6.5.7.1).
    pub const ASSOCIATION_FORM: &str = "DT0368";
    /// A formal port associated more than once, more positional actuals
    /// than ports, or the individual associations of a formal not in one
    /// contiguous sequence (LRM 6.5.7.1, 6.5.7.3).
    pub const PORT_ASSOCIATION: &str = "DT0369";
    /// A guarded assignment without a signal GUARD of type BOOLEAN visible
    /// (LRM 11.6).
    pub const GUARD: &str = "DT0370";
    /// A concurrent signal assignment whose target is neither a guarded
    /// nor an unguarded target, or a guarded target of an assignment that
    /// is not guarded (LRM 11.6).
    pub const GUARDED_TARGET: &str = "DT0371";
    /// A null waveform element in a concurrent signal assignment (LRM
    /// 11.6).
    pub const CONCURRENT_NULL: &str = "DT0372";
    /// A source of an implicit signal GUARD: a signal assignment to it, or
    /// the GUARD as the actual of an out or inout signal parameter, or of a
    /// port whose mode is out, inout, buffer or linkage (LRM 11.2, 6.4.2.3,
    /// 14.7.2).
    pub const GUARD_SOURCE: &str = "DT0373";
    /// A statement of an entity statement part that is not passive: a
    /// process that contains a signal assignment, or that or a concurrent
    /// procedure call calling a procedure that contains one, directly or
    /// through the procedures it calls (LRM 3.2.4, 11.3, 11.4).
    pub const PASSIVE: &str = "DT0374";
    /// An aggregate that breaks the rules of its associations or choices.
    pub const AGGREGATE: &str = "DT0319";
    /// An allocator whose subtype indication breaks the rules of allocators.
    pub const ALLOCATOR: &str = "DT0320";
    /// An expression, range or subtype that is not static, or not locally
    /// static, where the language requires it (LRM 9.4).
    pub const NOT_STATIC: &str = "DT0386";
    /// A declaration that breaks a rule of protected types: a method
    /// parameter or result of an access or file type, an initial value or
    /// default of a protected type, a variable of a protected type inside
    /// its own body (LRM 5.6.2, 6.4.2.4, 6.5.2).
    pub const PROTECTED: &str = "DT0387";
    /// A suffix selected from an object of a protected type that names no
    /// method of the type (LRM 8.3).
    pub const METHOD: &str = "DT0385";
    /// `.all` selected from a prefix that is not of an access type
    /// (LRM 8.3).
    pub const DEREFERENCE: &str = "DT0388";
    /// A default expression of an interface object of mode linkage, of a
    /// signal parameter or of a variable parameter of mode out or inout
    /// (LRM 6.5.2).
    pub const DEFAULT: &str = "DT0389";
    /// A pure function whose result subtype is of an access type or has a
    /// subelement of one (LRM 4.2.1).
    pub const PURE_ACCESS: &str = "DT0390";
    /// A configuration specification without an entity aspect (LRM
    /// 7.3.2.1).
    pub const ENTITY_ASPECT: &str = "DT0322";
    /// A configuration specification after one for `all` or `others`
    /// instances of the same component in the same declarative part (LRM
    /// 7.3.1).
    pub const SPEC_AFTER_ALL: &str = "DT0391";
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

pub(crate) fn join(file: SourceFile, unit: FileAstId, key: Option<BodyKey>) -> Arena {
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

/// Whether the arena specifies an attribute with the name FOREIGN.
#[salsa::tracked]
pub(crate) fn names_foreign_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> bool {
    let is_foreign = |d: &hir::Decl| {
        let named = d.name.as_ref().is_some_and(|n| n.as_str() == "foreign");
        named && matches!(d.kind, hir::DeclKind::AttributeSpec { .. })
    };
    match join(file, unit_ast, key) {
        Arena::Unit(u) => hir::item_tree(db, u).decls.iter().any(is_foreign),
        Arena::Body(b) => hir::body(db, b).locals.decls.iter().any(is_foreign),
    }
}

/// Whether a declaration of `arena` can be of a foreign subprogram.
pub(crate) fn may_be_foreign(db: &dyn Db, arena: Arena) -> bool {
    let (file, ast, key) = split(arena);
    !matches!(file.origin(db), crate::db::Origin::Bundled(_))
        && *names_foreign_query(db, file, ast, key)
}

/// The declarations that `arena` decorates with the attribute FOREIGN of
/// package STANDARD, each with the specification.
pub(crate) fn foreign_specs(
    db: &dyn Db,
    project: Project,
    arena: Arena,
) -> Vec<(crate::resolve::DeclKey, hir::DeclId)> {
    let (file, ast, key) = split(arena);
    if !*names_foreign_query(db, file, ast, key) {
        return Vec::new();
    }
    let typed = infer_arena(db, project, arena);
    let mut out = Vec::new();
    for d in &typed.decorations {
        if is_standard_foreign(db, &d.attribute) {
            out.extend(d.entities.iter().filter_map(|e| match e {
                crate::resolve::Def::Decl(k) => Some((k.clone(), d.spec)),
                _ => None,
            }));
        }
    }
    out
}

/// Whether the declaration `k` is of a foreign subprogram, one with the
/// attribute FOREIGN of package STANDARD (LRM 4.3, 16.3), or can be one
/// because typing does not know which subprogram of its name has it. Those of
/// the bundled packages, which the tool implements itself, are none.
pub(crate) fn is_foreign(db: &dyn Db, project: Project, k: &crate::resolve::DeclKey) -> bool {
    if !may_be_foreign(db, k.arena) {
        return false;
    }
    let own = crate::resolve::Def::Decl(k.uninstantiated());
    let typed = infer_arena(db, project, k.arena);
    let mut decorated = typed.decorations.iter();
    decorated.any(|d| is_standard_foreign(db, &d.attribute) && d.entities.contains(&own))
        || typed.undecorated.iter().any(|(attribute, class, name)| {
            use hir::EntityClass as C;
            *name == k.name
                && matches!(class, C::Function | C::Procedure)
                && is_standard_foreign(db, attribute)
        })
}

/// The type of the loop or generate parameter `k` where only expression
/// typing tells it, as for the range of a call. None through an instance.
pub(crate) fn parameter_type(
    db: &dyn Db,
    project: Project,
    k: &crate::resolve::DeclKey,
) -> Option<crate::ty::Ty> {
    if k.instance.is_some() {
        return None;
    }
    let (file, ast, key) = split(k.arena);
    let d = table_query(db, file, ast, key).find(k)?;
    let inferred = infer_arena(db, project, k.arena);
    let mut parameters = inferred.parameters.iter();
    parameters.find(|(x, _)| *x == d).map(|(_, t)| t.clone())
}

/// What each name expression of an arena denotes, by the resolution narrowed
/// by profile: candidates hidden at the place are gone already.
pub(crate) fn resolution(db: &dyn Db, project: Project, arena: Arena) -> FastMap<ExprId, Res> {
    let resolved = crate::ty::narrowed(db, project, arena);
    let mut res = FastMap::default();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
        }
    }
    res
}

/// Type every expression of an arena with an engine `prepare` sets up.
fn run<'a>(
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    prepare: impl FnOnce(&mut Engine<'a>),
) -> Engine<'a> {
    let (file, unit_ast, key) = split(arena);
    let resolved = crate::ty::narrowed(db, project, arena);
    let res = resolution(db, project, arena);
    let table = table_query(db, file, unit_ast, key);
    let types = crate::ty::arena_types(db, project, arena);
    match arena {
        Arena::Unit(u) => {
            let tree = hir::item_tree(db, u);
            let src = Src::Unit(hir::decl_exprs(db, u));
            let mut e = Engine::new(db, project, arena, src, res, table);
            prepare(&mut e);
            e.declarations(&tree, &types.decls);
            e.formal_conversions();
            e.inc_uses(&tree, &resolved.uses, &types.issues);
            e
        }
        Arena::Body(b) => {
            let body = hir::body(db, b);
            let src = Src::Body(body.clone());
            let mut e = Engine::new(db, project, arena, src, res, table);
            prepare(&mut e);
            e.declarations(&body.locals, &types.decls);
            e.body(b, &body);
            e.formal_conversions();
            e.inc_uses(&body.locals, &resolved.uses, &types.issues);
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
