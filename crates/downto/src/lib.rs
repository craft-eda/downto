//! Lossless VHDL-2008 lexer and simple design-unit parser.
use std::ops::Range;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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

mod parser;
pub use parser::{
    Bounds, DeclKind, Declaration, Direction, Entity, ExprKind, ExprNode, Initializer, Name,
    Parsed, Unit, UnitKind, UseClause, parse,
};

mod session;
pub use session::{Analysis, IndexedEntity, Session};
pub mod binding;
