//! Name resolution: declarative regions, visibility, use clauses, expanded
//! names and labels (LRM 1076-2008 clause 12, with the naming rules of
//! clauses 4 to 8).
//!
//! Every query here is offset-free and keyed by unit, body, region or
//! container, never by expression:
//!
//! - [`table`] lists the names each region of a unit or body declares, with
//!   positions derived from HIR ordinals. It reads one item tree.
//! - [`exports`] lists the names a package, package instance or interface
//!   package makes visible by selection. It reads item trees only.
//! - [`region_imports`] resolves the use clauses and context references of
//!   one region in order.
//! - [`resolve_name`] answers what a simple name denotes at a position of a
//!   region, as a [`Visible`] candidate set, following the hiding rules of
//!   LRM 12.3 and 12.4.
//! - [`resolve_unit`] and [`resolve_body`] resolve every name use of the
//!   declarations of a unit and of one body, with their diagnostics, the
//!   place each name was looked up from and the declaration each body
//!   completes.
//! - [`candidates_at`] gives each candidate of a simple name at a place
//!   with how it became visible, for hiding by profile in the type stage;
//!   [`decl_depth`], [`arena_depth`], [`body_parent`] and [`enclosing`]
//!   describe how regions and bodies nest.
//!
//! Results refer to declarations by [`DeclKey`], a location made of names,
//! labels and AST ids that survives edits elsewhere in the unit. Units other
//! than the one being resolved are read through their item trees only, so an
//! edit to an initial value or a body in one unit never re-runs resolution of
//! another. Names whose prefix denotes an object or a call are deferred to
//! typing. Overloadable declarations accumulate as candidate sets: profiles
//! decide between them in the types stage. Positions become byte ranges only
//! in [`report`].
pub use data::{block_maps_query, instantiated_query, instantiations_query};
mod bodies;
mod bound;
mod cycles;
mod data;
mod deferred;
mod header_map;
mod imports;
mod instances;
mod report;
mod scope;
mod table;
mod through;
mod visible;
mod walk;

pub use bodies::{
    PackageBodies, completing_bodies_query, declared_generics_query, package_bodies_in_query,
};
pub(crate) use bodies::{declared_generic, generic_pairs, spec_region, subprogram_body};
pub(crate) use bound::{default_entity, generate_parameter};
pub(crate) use cycles::{CHAIN, components, decl_roots, mutual};
pub use cycles::{
    cycle_peers_query, depends_on_itself, named_packages_query, naming_cycles_query,
    site_depends_on_itself,
};
pub(crate) use data::Held;
pub use data::{instance_target, unit_id};
pub(crate) use deferred::choice_issue;
pub use imports::{
    Container, ExportSource, Exports, Import, ImportKind, RegionImports, export_source_query,
    exported_query, exports_query, generic_unit_query, region_imports_query,
};
pub(crate) use imports::{
    alias_before, imports_before, is_uninstantiated_subprogram, no_type_mark, undenoted,
    uninstantiated_package, uninstantiated_unit,
};
pub use instances::{holding_cycles_query, instance_cycles_query, instantiated_packages_query};
pub use report::{
    BindReport, BindUnit, Category, ResolvedUse, UnitReport, cycle_ids, decl_span, dependencies,
    describe, is_primary, report, report_with, resolved, shortest_cycles, unit_report,
    unit_report_query, unit_report_with, used_units,
};
pub(crate) use report::{Nodes, decl_span_in, def_span_in, label_span, locate};
pub(crate) use scope::extended_unit;
#[cfg(test)]
pub(crate) use scope::in_external_configuration;
pub(crate) use scope::primary_entity;
pub use scope::{
    Frame, arena_depth, body_parent, chain, decl_depth, enclosing, extends, region_path, same_part,
};
pub(crate) use table::overloadable;
pub use table::{Item, ItemDef, RTable, RegionSeg, Table, table_query};
pub(crate) use through::denoted_in_blocks;
pub use through::{header_package_query, mapped_package_query};
pub use visible::{
    Imported, Visible, alias_index_query, alias_members_query, candidates_at, decl_kind_query,
    imported_query, providers_index_query, providers_query, resolve_name_at_query,
    resolve_name_query, subtype_mark_query, text_name_query,
};
pub(crate) use visible::{canonical_frame, component_of, container_of};
pub(crate) use walk::own_list_issue;
pub(crate) use walk::predefined_attribute;
pub use walk::{alias_attribute_specs_query, resolve_body_query, resolve_unit_query};

use crate::base::Name;
use crate::db::Db;
use crate::hir::{Body, BodyId, ExprId, ItemTree, RegionId, StmtId};
use crate::index::UnitSource;
use std::sync::Arc;

/// Whether the attribute is FOREIGN of package STANDARD (LRM 16.3).
pub(crate) fn is_standard_foreign(db: &dyn Db, attribute: &DeclKey) -> bool {
    let Arena::Unit(unit) = attribute.arena else {
        return false;
    };
    attribute.name.as_str() == "foreign"
        && attribute.instance.is_none()
        && unit_id(db, unit)
            .is_some_and(|id| id.library.as_str() == "std" && id.primary.as_str() == "standard")
}

/// Diagnostic codes of name resolution. DT0206 to DT0209 keep the meanings
/// of the binding prototype.
pub mod code {
    /// No visible declaration of the name.
    pub const UNDECLARED: &str = "DT0206";
    /// Use clauses make two different declarations visible that hide each
    /// other, so the name denotes neither.
    pub const CONFLICT: &str = "DT0207";
    /// A second declaration of a name in one declarative region that is
    /// not an overload, a completion or a label, a literal listed twice in
    /// one type, or a second body of a protected type.
    pub const DUPLICATE: &str = "DT0208";
    /// A package's use clause names the package itself.
    pub const SELF_IMPORT: &str = "DT0209";
    /// The name is declared, but only after this place or by the
    /// declaration this place belongs to.
    pub const BEFORE_DECLARATION: &str = "DT0213";
    /// The selected suffix is not declared in the package, library or
    /// construct the prefix denotes.
    pub const NOT_IN_CONTAINER: &str = "DT0214";
    /// The prefix of a selected name or use clause cannot be selected from.
    pub const NOT_SELECTABLE: &str = "DT0215";
    /// A label declared twice in one region, or a label and a declaration
    /// sharing a name.
    pub const DUPLICATE_LABEL: &str = "DT0216";
    /// An instantiated component is not declared.
    pub const MISSING_COMPONENT: &str = "DT0217";
    /// The name denotes a declaration of the wrong kind for its place.
    pub const WRONG_KIND: &str = "DT0218";
    /// A named association names no formal of the instantiated unit.
    pub const NO_SUCH_FORMAL: &str = "DT0219";
    /// A subprogram declaration, deferred constant or protected type
    /// declaration has no completion where the language requires one.
    pub const MISSING_COMPLETION: &str = "DT0220";
    /// A completion does not conform to its declaration.
    pub const NONCONFORMING: &str = "DT0221";
    /// A deferred constant named before the end of its full declaration
    /// outside an interface default that LRM 4.8 admits.
    pub const DEFERRED_EARLY: &str = "DT0222";
    /// A constant declared without a value outside a package declaration.
    pub const NO_VALUE: &str = "DT0223";
    /// An actual of the generic map of a package header reads a generic of
    /// that header that has no value yet, or makes one denote itself.
    pub const GENERIC_BEFORE_VALUE: &str = "DT0224";
    /// A port or parameter named in a declaration of its own interface
    /// list.
    pub const OWN_LIST: &str = "DT0225";
}

/// The holder of declarations: the item tree of a design unit, or the local
/// declarations of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Arena {
    Unit(UnitSource),
    Body(BodyId),
}

impl Arena {
    pub fn unit(self) -> UnitSource {
        match self {
            Self::Unit(u) => u,
            Self::Body(b) => b.unit(),
        }
    }
}

/// The declarations of an arena, shared with the database: one tree can be
/// asked for once for each of its declarations.
pub enum Tree {
    Unit(Arc<ItemTree>),
    Body(Arc<Body>),
}

impl std::ops::Deref for Tree {
    type Target = ItemTree;
    fn deref(&self) -> &ItemTree {
        match self {
            Self::Unit(t) => t,
            Self::Body(b) => &b.locals,
        }
    }
}

pub fn arena_tree(db: &dyn Db, arena: Arena) -> Tree {
    match arena {
        Arena::Unit(u) => Tree::Unit(crate::hir::item_tree(db, u)),
        Arena::Body(b) => Tree::Body(crate::hir::body(db, b)),
    }
}

/// One declarative region of an arena, by position. Used to key queries of
/// the unit being resolved; never stored in results other units read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeId {
    pub arena: Arena,
    pub region: RegionId,
}

/// A stable declaration identity: its arena, the path of named regions
/// from the arena's root to the region that declares it, its designator and
/// which of the declarations of that designator in the region it is.
/// Adding or removing declarations of other designators, adding one of
/// the same designator after it, or adding a homograph with another
/// profile anywhere leaves it unchanged.
///
/// A declaration of an uninstantiated package seen through a package
/// instance or an interface package also carries that instance: the same
/// declaration seen through two instances is two declarations.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeclKey {
    pub arena: Arena,
    pub region: Arc<[RegionSeg]>,
    pub name: Name,
    pub which: Homograph,
    pub instance: Option<Arc<Instance>>,
}

/// Which of the declarations of one designator in one region a declaration
/// is: its profile as written, and its index among the declarations of the
/// designator with that profile. Homographs of different profiles keep
/// their identities when another is inserted before them.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Homograph {
    /// The kind and the parameter and result type marks, by their final
    /// segment, of a subprogram; the signature of an alias; the type of an
    /// enumeration literal. Empty for other declarations.
    pub profile: Arc<str>,
    pub nth: u32,
}

/// The package instance or interface package a declaration is seen
/// through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// That of the fields below: an instance nested in others is named
    /// through each of them, and hashing the name would follow them all.
    hash: u64,
    pub container: Container,
    /// The length of the region path of the uninstantiated package: the
    /// declaration's path below it is its path within the instance.
    pub depth: u32,
}

impl Instance {
    pub fn new(container: Container, depth: u32) -> Self {
        use std::hash::{Hash, Hasher};
        let mut h = crate::base::FastHasher::default();
        (&container, depth).hash(&mut h);
        Self {
            hash: h.finish(),
            container,
            depth,
        }
    }
}

impl std::hash::Hash for Instance {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

impl DeclKey {
    /// The declaration itself, without the instance it is seen through.
    pub fn uninstantiated(&self) -> DeclKey {
        DeclKey {
            instance: None,
            ..self.clone()
        }
    }
}

/// A position in a region's entry sequence. Entries at a position below a
/// place's position are visible there. Ordinal `n` of the item tree maps
/// to `n + 1`, so implicit declarations can precede every entry; the low
/// half orders the elements of an interface list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos(pub u64);

impl Pos {
    /// Before every entry: implicit library names and `use std.standard.all`.
    pub const START: Pos = Pos(0);
    /// After every entry: statement parts.
    pub const END: Pos = Pos(u64::MAX);
    pub fn at(ordinal: u32, sub: u32) -> Pos {
        Pos(((u64::from(ordinal) + 1) << 32) | u64::from(sub))
    }
    /// Just after the entry with `ordinal`, including it.
    pub fn through(ordinal: u32) -> Pos {
        Pos::at(ordinal, u32::MAX)
    }
    /// What the positions of one entry of a region, or of the entries of
    /// one interface list, share.
    fn entry(self) -> u64 {
        self.0 >> 32
    }
    /// Whether this is the position of an entry of an interface list.
    fn in_list(self) -> bool {
        !matches!(self.0 as u32, 0 | u32::MAX)
    }
}

/// What a name can denote.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Def {
    Decl(DeclKey),
    /// The predefined operations of the type declared by this declaration.
    Implicit(DeclKey),
    /// A logical library, by its actual name: WORK is replaced by the
    /// library of the referring file.
    Library(Name),
    /// A design unit.
    Unit(UnitSource),
    /// An alternative label of the if or case generate statement whose
    /// label is the declaration.
    Alternative(DeclKey, Name),
}

/// Why a name was not resolved here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Defer {
    /// A suffix selected from an object or a function result: a record
    /// element or protected method, typed later.
    Field,
    /// A choice of an aggregate that is a simple name: a record element
    /// or an expression denoting an index value, which only the type of the
    /// aggregate tells apart.
    Choice,
    /// A segment of an external pathname, bound at elaboration.
    External,
}

/// The resolution of one name use.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Res {
    /// One declaration, library or unit.
    Def(Def),
    /// Two or more overloadable candidates, kept for overload resolution.
    Overloaded(Arc<[Def]>),
    Deferred(Defer),
    /// The formal of a named association: the interface declaration when
    /// the instantiated unit is known, otherwise left to overload resolution.
    Formal(Option<Def>),
    PredefinedAttribute,
    Unresolved,
}

/// The offset-free place of a name use or a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Site {
    /// The designator of a name expression: the name itself, the suffix of
    /// a selected name or the designator of an attribute name.
    Expr(Arena, ExprId),
    /// Segment `seg` of the pathname of an external name.
    Path(Arena, ExprId, u32),
    /// The architecture name of an entity aspect or entity instantiation
    /// whose entity name is the expression.
    Arch(Arena, ExprId),
    /// Segment `seg` of name `name` of the `clause`th use clause or context
    /// reference of a region.
    Use {
        scope: ScopeId,
        clause: u32,
        name: u32,
        seg: u32,
    },
    /// The label of a next or exit statement.
    Label(BodyId, StmtId),
    /// The defining name of a declaration.
    Decl(DeclKey),
    /// Entity designator `index` of an attribute specification, or label
    /// `index` of the instantiation list of a configuration specification.
    Item(Arena, crate::hir::DeclId, u32),
    /// Label `index` of the instantiation list of a component configuration.
    RegionItem(ScopeId, u32),
    /// The name of a block configuration's block specification.
    BlockSpec(ScopeId),
    /// The alternative label of an if or case generate alternative.
    Alternative(ScopeId),
    /// Segment `seg` of the entity name after `of` in an architecture or
    /// configuration.
    Target(UnitSource, u32),
}

/// One resolved name use.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NameUse {
    pub site: Site,
    pub name: Name,
    pub res: Res,
    /// The region and position the name was looked up from, for a name of
    /// an expression, a type mark or another name that names resolve at a
    /// place; None for names resolved otherwise, such as use clauses,
    /// labels of configuration items and formals.
    pub at: Option<Frame>,
}

/// How an overloadable candidate became visible at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Visibility {
    /// Declared in an enclosing region, or a predefined operation of a type
    /// declared there; a larger depth ([`decl_depth`]) is further inside.
    Direct(u32),
    /// Made potentially visible by a use clause.
    Imported,
}

/// A candidate of an overload set with how it became visible.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Candidate {
    pub def: Def,
    pub visibility: Visibility,
}

/// An offset-free resolution diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    pub code: &'static str,
    pub site: Site,
    pub message: String,
    pub related: Vec<(Site, String)>,
}

/// Name uses and diagnostics of a unit's declarations or of one body.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Resolved {
    pub uses: Vec<NameUse>,
    pub issues: Vec<Issue>,
    /// Each subprogram body, protected type body and nested package body of
    /// this arena that completes a declaration, with the key of that
    /// declaration: the specification of the subprogram, the protected type
    /// declaration or the package.
    pub specs: Vec<(DeclKey, DeclKey)>,
}
