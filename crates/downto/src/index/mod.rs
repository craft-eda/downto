//! The index stage: stable AST ids, design units per file and per library,
//! memoised unit lookup, context clauses and the dependency order.
//!
//! Every query above [`crate::db::parse`] is offset-free. Positions are kept as
//! [`Site`]s (a unit plus the ordinal path to a name inside it) and turn into
//! byte spans only in [`report`], so an edit inside one unit's body leaves
//! [`library_units`] and every lookup unchanged and their dependents green.
mod ast_id;
mod context;
mod summary;
mod units;

pub use ast_id::{AstIdMap, AstPtr, FileAstId, is_item};
pub use context::{Context, Dep, context_of};
pub use summary::{
    Dependency, IndexReport, Listing, Structure, StructureUnit, UnitInfo, issue_diagnostic, report,
    structure,
};
pub use units::{
    ContextItem, Entry, Expect, FileUnits, Seg, Target, UnitLookup, UnitMap, UnitRef, UnitStub,
    ast_id_map, file_units, library_units, lookup_unit, secondaries,
};
#[cfg(test)]
pub(crate) use units::{Declared, from_manifest};

use crate::base::Name;
use crate::db::SourceFile;
use std::fmt;

/// Kinds of library units (LRM 13.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitKind {
    Entity,
    Package,
    PackageInstance,
    Configuration,
    Context,
    Architecture,
    PackageBody,
}

impl UnitKind {
    pub fn is_primary(self) -> bool {
        !matches!(self, Self::Architecture | Self::PackageBody)
    }
    /// The word the dump and diagnostics use.
    pub fn word(self) -> &'static str {
        match self {
            Self::Entity => "entity",
            Self::Package => "package",
            Self::PackageInstance => "package instance",
            Self::Configuration => "configuration",
            Self::Context => "context",
            Self::Architecture => "architecture",
            Self::PackageBody => "package body",
        }
    }
}

/// Name-based identity of a design unit. Duplicates share a `UnitId` and
/// are told apart by their [`UnitSource`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitId {
    pub library: Name,
    pub kind: UnitKind,
    /// The unit's own name, or the entity or package of a secondary unit.
    pub primary: Name,
    /// The architecture name.
    pub secondary: Option<Name>,
}

impl fmt::Display for UnitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.library, self.primary)?;
        match (&self.secondary, self.kind) {
            (Some(arch), _) => write!(f, "({arch})"),
            (None, UnitKind::PackageBody) => write!(f, " body"),
            _ => Ok(()),
        }
    }
}

/// The source of one design unit: a file and the unit's AST id in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitSource {
    pub file: SourceFile,
    pub ast: FileAstId,
}

/// The position of a name inside a design unit, free of byte offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Loc {
    /// The unit's defining name.
    UnitName,
    /// The entity of an architecture or configuration, or the uninstantiated
    /// package of an instantiation; `seg` counts the segments of the name.
    Target { seg: u32 },
    /// Segment `seg` of name `name` in context item `item`; [`Loc::WHOLE`]
    /// denotes the entire name.
    Context { item: u32, name: u32, seg: u32 },
    /// The context items before a context declaration.
    Preceding,
    /// Segment `seg` of the `index`th entity aspect or instantiated unit;
    /// [`Loc::ARCH`] denotes its architecture name.
    Ref { index: u32, seg: u32 },
    /// The architecture named by a configuration's block configuration.
    ConfigArch,
}

impl Loc {
    pub const ARCH: u32 = u32::MAX;
    pub const WHOLE: u32 = u32::MAX;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Site {
    pub unit: UnitSource,
    pub loc: Loc,
}

/// An offset-free diagnostic. [`report`] resolves its sites to spans.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    pub code: &'static str,
    pub site: Site,
    pub message: String,
    pub related: Vec<(Site, String)>,
}

/// Diagnostic codes of the index stage.
pub mod code {
    pub const LIBRARY_NOT_VISIBLE: &str = "DT0200";
    pub const DUPLICATE_UNIT: &str = "DT0201";
    pub const MISSING_UNIT: &str = "DT0202";
    pub const AMBIGUOUS_UNIT: &str = "DT0203";
    pub const WRONG_KIND: &str = "DT0204";
    pub const FOREIGN_ENTITY: &str = "DT0205";
    pub const CONTEXT_CYCLE: &str = "DT0210";
    pub const DEPENDENCY_CYCLE: &str = "DT0211";
    pub const WORK_IN_CONTEXT: &str = "DT0212";
    /// Context items before a context declaration.
    pub const CONTEXT_BEFORE_CONTEXT: &str = "DT0226";
}
