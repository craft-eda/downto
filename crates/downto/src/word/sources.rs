//! What the sources can have that the design does not show: a part of the
//! hierarchy that is missing is one of the texts, and the texts say what it can
//! hold at most (WS-2).
use super::activity;
use crate::base::{FastMap, FileId};
use crate::db::{Db, Origin, Project, SourceFile};
use crate::design::{Design, SourceSpan};
use crate::hir::{DeclKind, EntityClass, ObjectClass, Purity, SubprogramForm};
use crate::index::{UnitSource, file_units};
use crate::infer::{arenas, infer_arena, is_standard_foreign};
use crate::resolve::{DeclKey, Def, describe};
use crate::syntax::ast::{self, AstNode, LibraryUnit};
use crate::syntax::{SyntaxKind, SyntaxNode};
use crate::ty::{DeclTy, decl_kind, decl_type};

/// What can observe signals without being in the design.
pub(super) struct Sources {
    /// Something is unknown and a text can have an external name (LRM 8.7).
    pub external: bool,
    /// A part of the hierarchy is missing and an architecture has the attribute
    /// FOREIGN of package STANDARD (LRM 16.3).
    pub architecture: bool,
    /// The name of a subprogram with that attribute that is not inert
    /// ([`is_inert`]), or that typing does not know, called or not.
    pub subprogram: Option<String>,
    /// There is a PSL verification unit (LRM 13.1).
    pub verification: bool,
}

/// What has the attribute FOREIGN in the sources of the host.
#[derive(Default)]
struct Foreign {
    architecture: bool,
    /// As in [`Sources::subprogram`].
    subprogram: Option<String>,
}

impl Sources {
    pub fn new(db: &dyn Db, project: Project, design: &Design) -> Self {
        let known = design.units.iter().all(|d| d.unit.unknowns.is_empty());
        let foreign = foreign(db, project);
        Self {
            external: !known && has_external(db, project),
            architecture: foreign.architecture && design.units.iter().any(activity::is_incomplete),
            subprogram: foreign.subprogram,
            verification: has_verification(db, project),
        }
    }
}

/// Whether the declaration is a pure function without a signal parameter: it has
/// no effect but its result (LRM 4.2.1). An instance of a generic one is not told
/// from others. An alias does not come here, as typing gives the attribute to the
/// subprogram it denotes.
fn is_inert(db: &dyn Db, project: Project, k: &DeclKey) -> bool {
    let is_pure = match decl_kind(db, k) {
        Some(DeclKind::Subprogram {
            function,
            purity,
            form,
            ..
        }) => function && purity != Some(Purity::Impure) && form != SubprogramForm::Instance,
        _ => false,
    };
    is_pure
        && match decl_type(db, project, k) {
            DeclTy::Subprogram(p) => p.params.iter().all(|p| p.class != ObjectClass::Signal),
            _ => false,
        }
}

/// The processes that declare a subprogram with a statement that can drive a
/// signal and that is not called. Each has a driver for that signal too (LRM
/// 14.7.2), and the design has only the subprograms that are called.
pub(super) struct Drivers<'a> {
    db: &'a dyn Db,
    files: FastMap<FileId, SourceFile>,
    design: &'a Design,
}

impl<'a> Drivers<'a> {
    pub fn new(db: &'a dyn Db, project: Project, design: &'a Design) -> Self {
        let files = project.files(db);
        Self {
            db,
            files: files.iter().map(|f| (f.id(db), *f)).collect(),
            design,
        }
    }

    /// Whether the process statement at `at`, or with its label there, is one.
    /// The design has the subprograms with their names at `called`.
    pub fn has(&self, at: SourceSpan, called: &[SourceSpan]) -> bool {
        let file = self.files.get(&self.design.files[at.file as usize].id);
        let Some(file) = file else { return false };
        let range = at.start..at.end;
        let mut next = Some(crate::db::parse(self.db, *file).tree.clone());
        while let Some(n) = &next
            && n.kind() != SyntaxKind::ProcessStatement
        {
            next = n.child_containing(&range);
        }
        let part = next.and_then(|p| p.first_child_of(SyntaxKind::DeclarativePart));
        part.is_some_and(|p| {
            use SyntaxKind::{SubprogramBody, SubprogramInstantiation};
            // A body within another one stands after it.
            let bodies = p.descendants().filter(|n| n.kind() == SubprogramBody);
            let bodies: Vec<_> = bodies.map(|n| (n.text_range(), n)).collect();
            let of = |s: &SourceSpan| {
                let is_in = |r: &std::ops::Range<usize>| r.contains(&s.start);
                bodies
                    .iter()
                    .rposition(|(r, _)| s.file == at.file && is_in(r))
            };
            let called: Vec<usize> = called.iter().filter_map(of).collect();
            let mut list = bodies.iter().enumerate();
            list.any(|(i, (_, n))| !called.contains(&i) && can_drive(n))
                || p.descendants().any(|n| n.kind() == SubprogramInstantiation)
        })
    }
}

/// Whether a statement in the subprogram assigns to a signal, by a force or
/// release too, or calls a procedure, which can have one as a parameter.
fn can_drive(body: &SyntaxNode) -> bool {
    use SyntaxKind as K;
    let is = |n: SyntaxNode| {
        matches!(
            n.kind(),
            K::SimpleSignalAssignment
                | K::ConditionalSignalAssignment
                | K::SelectedSignalAssignment
                | K::SimpleForceAssignment
                | K::ConditionalForceAssignment
                | K::SelectedForceAssignment
                | K::SimpleReleaseAssignment
                | K::ProcedureCallStatement
        )
    };
    body.descendants().any(is)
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

fn is_bundled(db: &dyn Db, file: SourceFile) -> bool {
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
    // A specification has the name of the attribute.
    if !own.any(|f| is_named(&f.text(db))) {
        return out;
    }
    // Typing says what a specification decorates and with which attribute.
    for arena in units(db, project).into_iter().flat_map(|u| arenas(db, u)) {
        let typed = infer_arena(db, project, arena);
        // Where it does not know which subprogram that is, such as by a type of
        // the signature that it does not know, it can be any.
        for (attribute, class, designator) in &typed.undecorated {
            let class = matches!(class, EntityClass::Procedure | EntityClass::Function);
            if class && out.subprogram.is_none() && is_standard_foreign(db, attribute) {
                out.subprogram = Some(designator.to_string());
            }
        }
        for d in &typed.decorations {
            if !is_standard_foreign(db, &d.attribute) {
                continue;
            }
            for e in &d.entities {
                match e {
                    Def::Unit(_) => out.architecture = true,
                    Def::Decl(k) if out.subprogram.is_none() && !is_inert(db, project, k) => {
                        let text = describe(db, e, &k.name);
                        let name = text.split_once('@').map_or(text.as_str(), |(n, _)| n);
                        out.subprogram = Some(name.to_owned());
                    }
                    _ => {}
                }
            }
        }
    }
    out
}
