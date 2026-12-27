//! What the sources can have that the design does not show: a part of the
//! hierarchy that is missing is one of the texts, and the texts say what it can
//! hold at most (WS-2).
use super::activity;
use crate::base::FastSet;
use crate::db::{Db, Origin, Project};
use crate::design::{Body, Design, SubprogramKind};
use crate::hir::{self, DeclKind, Purity};
use crate::index::{UnitSource, file_units};
use crate::infer::{Fact, Via, arenas, infer_arena};
use crate::ir::subprogram_body_query;
use crate::resolve::{Arena, DeclKey, Def, unit_id};
use crate::syntax::ast::{self, AstNode, LibraryUnit};
use crate::ty::{Overload, decl_kind};

/// What can observe signals without being in the design.
#[derive(Clone, Copy, Default)]
pub(super) struct Sources {
    /// Something is unknown and a text can have an external name (LRM 8.7).
    pub external: bool,
    /// A part of the hierarchy is missing and an architecture has the attribute
    /// FOREIGN of package STANDARD (LRM 16.3), or something is unknown and a
    /// subprogram that is [`Foreign::subprogram`] has it.
    pub foreign: bool,
    /// Such a subprogram is called, or can be while the design is elaborated.
    pub called: bool,
    /// There is a PSL verification unit (LRM 13.1).
    pub verification: bool,
}

/// What has the attribute FOREIGN in the sources of the host.
#[derive(Clone, Copy, Default)]
struct Foreign {
    architecture: bool,
    /// A procedure or an impure function. A pure function has no effect (LRM
    /// 4.2.1).
    subprogram: bool,
    /// Such a subprogram that has a body in VHDL too. Evaluation runs that body,
    /// so the design need not show the calls.
    with_body: bool,
}

impl Sources {
    pub fn new(db: &dyn Db, project: Project, design: &Design) -> Self {
        let known = design.units.iter().all(|d| d.unit.unknowns.is_empty());
        let missing = || design.units.iter().any(activity::is_incomplete);
        let foreign = foreign(db, project);
        Self {
            external: !known && has_external(db, project),
            foreign: !known && (foreign.subprogram || foreign.architecture && missing()),
            called: foreign.with_body
                || foreign.subprogram && (calls(db, project, design) || elaborates(db, project)),
            verification: has_verification(db, project),
        }
    }
}

/// Whether the design calls a foreign subprogram of the host that can have an
/// effect. Those of the bundled packages have the one their package describes.
fn calls(db: &dyn Db, project: Project, design: &Design) -> bool {
    let files = project.files(db);
    let bundled: FastSet<_> = files
        .iter()
        .filter(|f| is_bundled(db, **f))
        .map(|f| f.id(db))
        .collect();
    design.units.iter().any(|d| {
        d.unit.subprograms.iter().any(|s| {
            let at = d.span(d.unit.declarations[s.declaration.index()].span);
            matches!(s.body, Body::Foreign(_))
                && !matches!(s.kind, SubprogramKind::Function { pure: true, .. })
                && !bundled.contains(&design.files[at.file as usize].id)
        })
    })
}

/// Whether the elaboration of a declaration can call an impure function of the
/// host. The design does not show each such call: not those of the packages,
/// and none in a type that nothing uses.
fn elaborates(db: &dyn Db, project: Project) -> bool {
    units(db, project).into_iter().any(|unit| {
        arenas(db, unit).into_iter().any(|arena| {
            // The expressions of a process or subprogram are in the design but
            // for those of its types, subtypes and aliases.
            let declares = match arena {
                Arena::Unit(_) => true,
                Arena::Body(b) => hir::body(db, b).locals.decls.iter().any(|d| {
                    let kind = &d.kind;
                    matches!(
                        kind,
                        DeclKind::Type(_) | DeclKind::Subtype | DeclKind::Alias { .. }
                    )
                }),
            };
            declares
                && infer_arena(db, project, arena).facts.iter().any(|f| {
                    let Fact::Typed(t) = f else { return false };
                    let Via::Overload(Overload::Decl(k)) = &t.via else {
                        return false;
                    };
                    !is_bundled(db, k.arena.unit().file) && is_impure(db, k)
                })
        })
    })
}

/// Whether the subprogram is not known to be a pure function.
fn is_impure(db: &dyn Db, k: &DeclKey) -> bool {
    match decl_kind(db, k) {
        Some(DeclKind::Subprogram {
            function, purity, ..
        }) => !function || purity == Some(Purity::Impure),
        Some(DeclKind::InterfaceSubprogram { .. }) => true,
        _ => false,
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

/// The design units of the host.
fn units(db: &dyn Db, project: Project) -> Vec<UnitSource> {
    let files = project.files(db);
    let own = files.iter().filter(|f| !is_bundled(db, **f));
    own.flat_map(|&file| {
        let units = file_units(db, file);
        let sources = units.units().iter();
        sources
            .map(|s| UnitSource { file, ast: s.ast })
            .collect::<Vec<_>>()
    })
    .collect()
}

/// What has the attribute FOREIGN in any library, elaborated or not.
fn foreign(db: &dyn Db, project: Project) -> Foreign {
    let mut out = Foreign::default();
    let name = "foreign";
    let is_named = |text: &str| {
        let mut words = text.as_bytes().windows(name.len());
        words.any(|w| w.eq_ignore_ascii_case(name.as_bytes()))
    };
    let files = project.files(db);
    let mut own = files.iter().filter(|f| !is_bundled(db, **f));
    // The attribute has no other name but by an alias, which names it.
    if !own.any(|f| is_named(&f.text(db))) {
        return out;
    }
    // Typing says what a specification decorates and with which attribute.
    for arena in units(db, project).into_iter().flat_map(|u| arenas(db, u)) {
        for d in &infer_arena(db, project, arena).decorations {
            if !is_standard(db, &d.attribute) {
                continue;
            }
            for e in &d.entities {
                match e {
                    Def::Unit(_) => out.architecture = true,
                    Def::Decl(k) if is_impure(db, k) => {
                        out.subprogram = true;
                        out.with_body |= subprogram_body_query(db, project, k.clone()).is_some();
                    }
                    _ => {}
                }
            }
        }
    }
    out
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
