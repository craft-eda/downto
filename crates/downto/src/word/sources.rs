//! What the sources can have that the design does not show: a part of the
//! hierarchy that is missing is one of the texts, and the texts say what it can
//! hold at most (WS-2).
use super::activity;
use crate::base::FastSet;
use crate::db::{Db, Origin, Project};
use crate::design::Design;
use crate::hir::{self, DeclKind, EntityClass};
use crate::index::{UnitKind, UnitSource, library_units};
use crate::infer::infer_arena;
use crate::resolve::{Arena, DeclKey, Def, unit_id};
use crate::syntax::ast::{self, AstNode, LibraryUnit};

/// What can observe signals without being in the design.
#[derive(Clone, Copy, Default)]
pub(super) struct Sources {
    /// Something is unknown and a text can have an external name (LRM 8.7).
    pub external: bool,
    /// A part of the hierarchy is missing and an architecture has the attribute
    /// FOREIGN of package STANDARD (LRM 16.3).
    pub foreign: bool,
    /// There is a PSL verification unit (LRM 13.1).
    pub verification: bool,
}

impl Sources {
    pub fn new(db: &dyn Db, project: Project, design: &Design) -> Self {
        let known = design.units.iter().all(|d| d.unit.unknowns.is_empty());
        let missing = || design.units.iter().any(activity::is_incomplete);
        Self {
            external: !known && has_external(db, project),
            foreign: !known && missing() && has_foreign(db, project),
            verification: has_verification(db, project),
        }
    }
}

/// Whether a text can have an external name, which begins with `<<`.
fn has_external(db: &dyn Db, project: Project) -> bool {
    let files = project.files(db);
    files.iter().any(|f| f.text(db).contains("<<"))
}

/// Whether a source has a verification unit. The design has none of them, and
/// which design entity one is bound to is not read (LRM 7.3.4, 14.2).
fn has_verification(db: &dyn Db, project: Project) -> bool {
    let files = project.files(db);
    let own = files.iter().filter(|f| !is_bundled(db, **f));
    own.into_iter().any(|&f| {
        let file = ast::SourceFile::cast(crate::db::parse(db, f).tree.clone());
        file.is_some_and(|file| {
            let mut units = file.design_units().filter_map(|u| u.library_unit());
            units.any(|u| matches!(u, LibraryUnit::VerificationUnit(_)))
        })
    })
}

fn is_bundled(db: &dyn Db, file: crate::db::SourceFile) -> bool {
    matches!(file.origin(db), Origin::Bundled(_))
}

/// Whether an architecture of any library has the attribute FOREIGN, elaborated
/// or not.
fn has_foreign(db: &dyn Db, project: Project) -> bool {
    let files = project.files(db);
    let own = files.iter().filter(|f| !is_bundled(db, **f));
    let libraries: FastSet<_> = own.map(|f| f.library(db)).collect();
    libraries.into_iter().any(|library| {
        let units = library_units(db, project, library);
        let mut entries = units.secondaries.values().flatten();
        entries.any(|e| e.kind == UnitKind::Architecture && is_foreign(db, project, e.source))
    })
}

fn is_foreign(db: &dyn Db, project: Project, architecture: UnitSource) -> bool {
    let tree = hir::item_tree(db, architecture);
    let of_architecture = |k: &DeclKind| {
        let class = Some(EntityClass::Architecture);
        matches!(k, DeclKind::AttributeSpec { class: c, .. } if *c == class)
    };
    // Typing says what a specification decorates and with which attribute.
    tree.decls.iter().any(|d| of_architecture(&d.kind))
        && infer_arena(db, project, Arena::Unit(architecture))
            .decorations
            .iter()
            .any(|d| is_standard(db, &d.attribute) && d.entities.contains(&Def::Unit(architecture)))
}

/// Whether the attribute is FOREIGN of package STANDARD.
fn is_standard(db: &dyn Db, attribute: &DeclKey) -> bool {
    let Arena::Unit(unit) = attribute.arena else {
        return false;
    };
    attribute.name.as_str() == "foreign"
        && attribute.instance.is_none()
        && unit_id(db, unit)
            .is_some_and(|id| id.library.as_str() == "std" && id.primary.as_str() == "standard")
}
