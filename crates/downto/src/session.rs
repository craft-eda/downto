//! On-demand, per-source analysis. The database and input handles stay private.
use crate::{Diagnostic, Source, SourceId, Span, SyntaxNode, Token, Unit, parse};
use salsa::Setter;
use std::collections::HashMap;
use std::sync::Arc;

/// One declaration owned by a snapshot, preserving source spelling.
#[derive(Debug, PartialEq, Eq)]
pub struct IndexedEntity {
    pub name: String,
    pub span: Span,
}

/// Immutable syntax and index for one source revision.
#[derive(Debug, PartialEq, Eq)]
pub struct Analysis {
    text: Arc<str>,
    tokens: Vec<Token>,
    missing: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
    unsupported: Vec<Diagnostic>,
    tree: SyntaxNode,
    entities: Vec<IndexedEntity>,
    units: Vec<Unit>,
    names: HashMap<String, Vec<usize>>,
}

impl Analysis {
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }
    pub fn missing(&self) -> &[Token] {
        &self.missing
    }
    /// Lexical and syntax diagnostics.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
    /// Valid constructs outside the subset that binding checks (DT0307).
    pub fn unsupported(&self) -> &[Diagnostic] {
        &self.unsupported
    }
    /// The lossless syntax tree of this revision.
    pub fn tree(&self) -> &SyntaxNode {
        &self.tree
    }
    pub fn units(&self) -> &[Unit] {
        &self.units
    }
    pub fn entities(&self) -> &[IndexedEntity] {
        &self.entities
    }
    /// Return all matching declarations in source order.
    pub fn lookup(&self, name: &str) -> impl Iterator<Item = &IndexedEntity> {
        self.names
            .get(&name.to_ascii_lowercase())
            .into_iter()
            .flatten()
            .map(|&i| &self.entities[i])
    }
}

#[salsa::input]
struct File {
    #[returns(copy)]
    id: u32,
    #[returns(clone)]
    text: Arc<str>,
}

#[salsa::tracked(returns(clone), no_eq)]
fn analyze_file(db: &dyn salsa::Database, file: File) -> Arc<Analysis> {
    let text = file.text(db);
    let parsed = parse(Source {
        id: SourceId(file.id(db)),
        text: &text,
    });
    // Move all tables out of the borrowed parse. Only entity spellings need copying.
    let entities = parsed
        .entities
        .into_iter()
        .map(|e| IndexedEntity {
            name: e.name.to_owned(),
            span: e.span,
        })
        .collect();
    Arc::new(Analysis {
        tokens: parsed.tokens,
        missing: parsed.missing,
        diagnostics: parsed.diagnostics,
        unsupported: parsed.unsupported,
        tree: parsed.tree,
        entities,
        units: parsed.units,
        names: parsed.names,
        text,
    })
}

#[salsa::db]
#[derive(Clone)]
struct Db {
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Db {}

impl Default for Db {
    fn default() -> Self {
        Self {
            storage: salsa::Storage::builder()
                .ingredient::<File>()
                .ingredient::<analyze_file>()
                .build(),
        }
    }
}

/// An isolated collection of source texts keyed by caller-assigned IDs.
#[derive(Default)]
pub struct Session {
    db: Db,
    files: HashMap<SourceId, File>,
}

impl Session {
    /// Add or replace a source without parsing. Identical edits are no-ops.
    pub fn set_source(&mut self, id: SourceId, text: impl Into<Arc<str>>) {
        let text = text.into();
        if let Some(&file) = self.files.get(&id) {
            if file.text(&self.db) != text {
                file.set_text(&mut self.db).to(text);
            }
        } else {
            self.files.insert(id, File::new(&self.db, id.0, text));
        }
    }

    /// Return a shared snapshot that remains valid after edits or session drop.
    pub fn analyze(&self, id: SourceId) -> Option<Arc<Analysis>> {
        self.files
            .get(&id)
            .map(|&file| analyze_file(&self.db, file))
    }
}
