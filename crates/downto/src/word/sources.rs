//! What the sources can have that the design does not show: a part of the
//! hierarchy that is missing is one of the texts, and the texts say what it can
//! hold at most (WS-2).
use super::activity;
use crate::Kind as TokenKind;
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
    /// Something is unknown and a source has an external name (LRM 8.7).
    pub external: bool,
    /// A source has an external name.
    pub named: bool,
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
        let named = has_external(db, project);
        let foreign = foreign(db, project);
        Self {
            external: !known && named,
            named,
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
    pub fn has(&self, at: SourceSpan, called: impl FnOnce() -> Vec<SourceSpan>) -> bool {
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
        let Some(part) = part else { return false };
        // The bodies, each before those in it, and where a statement is that can
        // drive a signal.
        let (mut bodies, mut drives) = (Vec::new(), Vec::new());
        // These hold no subprogram.
        let is_plain = |n: &SyntaxNode| {
            use SyntaxKind as K;
            matches!(
                n.kind(),
                K::VariableDeclaration
                    | K::ConstantDeclaration
                    | K::AliasDeclaration
                    | K::SubtypeDeclaration
                    | K::FileDeclaration
            )
        };
        let mut todo = vec![part];
        while let Some(n) = todo.pop() {
            let first = todo.len();
            todo.extend(n.children().filter(|n| !is_plain(n)));
            todo[first..].reverse();
            match n.kind() {
                SyntaxKind::SubprogramInstantiation => return true,
                SyntaxKind::SubprogramBody => bodies.push(n.text_range()),
                k if can_drive(k) => drives.push(n.text_range().start),
                _ => {}
            }
        }
        if bodies.is_empty() || drives.is_empty() {
            return false;
        }
        // A name stands at the head of its own body, before those in it.
        let mut is_called = vec![false; bodies.len()];
        for s in called().iter().filter(|s| s.file == at.file) {
            let before = bodies.partition_point(|b| b.start <= s.start);
            if let Some(b) = before.checked_sub(1)
                && s.start < bodies[b].end
            {
                is_called[b] = true;
            }
        }
        bodies.iter().zip(is_called).any(|(b, is_called)| {
            let first = drives.partition_point(|d| *d < b.start);
            !is_called && drives.get(first).is_some_and(|d| *d < b.end)
        })
    }
}

/// Whether a statement of this kind assigns to a signal, by a force or release
/// too, or calls a procedure, which can have one as a parameter.
fn can_drive(kind: SyntaxKind) -> bool {
    use SyntaxKind as K;
    matches!(
        kind,
        K::SimpleSignalAssignment
            | K::ConditionalSignalAssignment
            | K::SelectedSignalAssignment
            | K::SimpleForceAssignment
            | K::ConditionalForceAssignment
            | K::SelectedForceAssignment
            | K::SimpleReleaseAssignment
            | K::ProcedureCallStatement
    )
}

/// Whether a source has an external name. Nothing else has the delimiter `<<`
/// (LRM 15.3), so one with an error counts too, and a comment does not.
fn has_external(db: &dyn Db, project: Project) -> bool {
    let files = project.files(db);
    files.iter().any(|&f| {
        f.text(db).contains("<<") && {
            let parsed = crate::db::parse(db, f);
            let mut tokens = parsed.tree.tokens();
            tokens.any(|t| t.kind() == TokenKind::DoubleLess)
        }
    })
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
