//! Lossless VHDL-2008 lexer, concrete syntax tree and design-unit index.
//!
//! Modules are layered and each imports only modules of earlier layers, as
//! `tests/layering.rs` enforces: `base`, the syntax layer (`lexer`, `syntax`,
//! `parser`), `db`, `index`, `hir`, `resolve`, `ty`, `infer`, `ir`, `eval`,
//! `validate`, `elab`, then `nav`, the name occurrences the language server
//! navigates by, `design`, `word`, then the older `session` and `binding` prototype,
//! then `dump` and `api`, and above them the language server, `serve`. See
//! docs/decisions/0010-semantic-architecture.md.
use std::ops::Range;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub u32);

#[derive(Debug, Copy, Clone)]
pub struct Source<'a> {
    pub id: SourceId,
    pub text: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Span {
    pub source: SourceId,
    pub range: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: &'static str,
    pub span: Span,
}

#[derive(Debug, Default)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

mod lexer;
pub use lexer::{Kind, lex};

pub mod syntax;
pub use syntax::{SyntaxKind, SyntaxNode, SyntaxToken};

mod parser;
pub use parser::{
    Bounds, DeclKind, Declaration, Direction, Entity, ExprKind, ExprNode, Initializer, Name,
    Parsed, Unit, UnitKind, UseClause, parse,
};

mod session;
pub use session::{Analysis, IndexedEntity, Session};
pub mod binding;

pub mod api;
pub mod base;
mod db;
pub mod design;
pub mod dump;
mod elab;
mod eval;
pub mod hir;
pub mod index;
mod infer;
mod ir;
mod nav;
pub mod resolve;
pub mod serve;
pub mod ty;
mod validate;
pub mod word;
