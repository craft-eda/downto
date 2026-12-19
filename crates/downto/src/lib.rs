//! Lossless lexer and simple entity parser for VHDL sources.
use std::ops::Range;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct SourceId(pub u32);

#[derive(Debug, Copy, Clone)]
pub struct Source<'a> {
    pub id: SourceId,
    pub text: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub source: SourceId,
    pub range: Range<usize>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Kind {
    Entity,
    Is,
    End,
    Identifier,
    Semicolon,
    Whitespace,
    Comment,
    Unsupported,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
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

/// ASCII words other than entity, is and end remain unclassified identifiers.
/// Quoted strings and extended names are opaque until their syntax is supported.
/// Other unsupported characters are retained one UTF-8 scalar at a time.
pub fn lex(source: Source<'_>) -> Lexed {
    let mut result = Lexed::default();
    let mut chars = source.text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        let mut issue = None;
        let kind = match ch {
            ';' => Kind::Semicolon,
            '-' if chars.peek().is_some_and(|&(_, c)| c == '-') => {
                while chars.next_if(|&(_, c)| !matches!(c, '\r' | '\n')).is_some() {}
                Kind::Comment
            }
            '/' if chars.next_if(|&(_, c)| c == '*').is_some() => {
                // VHDL-2008 delimited comments end at the first closing pair.
                let mut closed = false;
                while let Some((_, c)) = chars.next() {
                    if c == '*' && chars.next_if(|&(_, c)| c == '/').is_some() {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    issue = Some(("DT0002", "unterminated delimited comment"));
                }
                Kind::Comment
            }
            '"' | '\\' => {
                // A doubled delimiter escapes itself. Stop before the newline
                // even on malformed input so recovery can see the next unit.
                while let Some((_, c)) = chars.next_if(|&(_, c)| !matches!(c, '\r' | '\n')) {
                    if c == ch && chars.next_if(|&(_, c)| c == ch).is_none() {
                        break;
                    }
                }
                issue = Some(("DT0001", "strings and extended identifiers are unsupported"));
                Kind::Unsupported
            }
            c if c.is_ascii_whitespace() => {
                while chars.next_if(|&(_, c)| c.is_ascii_whitespace()).is_some() {}
                Kind::Whitespace
            }
            c if c.is_ascii_alphabetic() => {
                while chars
                    .next_if(|&(_, c)| c.is_ascii_alphanumeric() || c == '_')
                    .is_some()
                {}
                let end = chars.peek().map_or(source.text.len(), |p| p.0);
                let word = &source.text[start..end];
                if word.ends_with('_') || word.contains("__") {
                    issue = Some(("DT0003", "invalid underscore in basic identifier"));
                    Kind::Unsupported
                } else if word.eq_ignore_ascii_case("entity") {
                    Kind::Entity
                } else if word.eq_ignore_ascii_case("is") {
                    Kind::Is
                } else if word.eq_ignore_ascii_case("end") {
                    Kind::End
                } else {
                    Kind::Identifier
                }
            }
            _ => {
                issue = Some((
                    "DT0001",
                    "unsupported character in the initial entity lexer",
                ));
                Kind::Unsupported
            }
        };
        let end = chars.peek().map_or(source.text.len(), |p| p.0);
        let span = Span {
            source: source.id,
            range: start..end,
        };
        if let Some((code, message)) = issue {
            result.diagnostics.push(Diagnostic {
                code,
                message,
                span: span.clone(),
            });
        }
        result.tokens.push(Token { kind, span });
    }
    result
}

mod parser;
pub use parser::{Entity, Parsed, parse};

mod session;
pub use session::{Analysis, IndexedEntity, Session};
