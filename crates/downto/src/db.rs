//! Salsa inputs and the database. Nothing here leaves the crate through the
//! public API; hosts use [`crate::api`].
use crate::base::{FileId, Name};
use crate::parser::parse_tree;
use crate::syntax::SyntaxNode;
use crate::{Diagnostic, Source};
use std::sync::Arc;

/// Where a source file came from. Only trusted origins may later receive
/// intrinsic acceleration; the index treats them alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    User,
    /// Bundled with the library, identified by a pinned content hash.
    Bundled(u64),
    HostTrusted,
}

/// Project-wide options.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Options {
    /// Libraries that the host promises to provide later, such as STD and
    /// IEEE before a standard library is bundled. Units missing from them are
    /// reported as external dependencies instead of diagnostics.
    pub external_libraries: Vec<Name>,
}

/// One source file and the logical library it is analysed into.
#[salsa::input(debug)]
pub struct SourceFile {
    #[returns(copy)]
    pub id: FileId,
    #[returns(clone)]
    pub path: Arc<str>,
    #[returns(clone)]
    pub text: Arc<str>,
    #[returns(clone)]
    pub library: Name,
    #[returns(copy)]
    pub origin: Origin,
}

/// The complete set of sources. Files are sorted by [`FileId`].
#[salsa::input(debug)]
pub struct Project {
    #[returns(clone)]
    pub files: Arc<[SourceFile]>,
    #[returns(clone)]
    pub options: Options,
}

/// Syntax of one file revision. Compared by identity, so every edit counts
/// as a change; offset-free queries above it restore early cutoff.
#[derive(Debug)]
pub struct Parse {
    pub tree: SyntaxNode,
    /// Lexical and syntax diagnostics in source order.
    pub diagnostics: Vec<Diagnostic>,
}

#[salsa::tracked(returns(clone), no_eq)]
pub fn parse(db: &dyn Db, file: SourceFile) -> Arc<Parse> {
    db.note_execution("parse");
    let text = file.text(db);
    let (tree, _, diagnostics) = parse_tree(Source {
        id: file.id(db),
        text: &text,
    });
    Arc::new(Parse { tree, diagnostics })
}

#[salsa::db]
pub trait Db: salsa::Database {
    /// Count one execution of a query body, for incremental tests.
    fn note_execution(&self, query: &'static str);
}
