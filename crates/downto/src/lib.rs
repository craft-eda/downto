//! Lossless lexical slice for simple VHDL entities. No grammar validation yet.
use std::ops::Range;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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

#[derive(Debug)]
pub struct Token {
    pub kind: Kind,
    pub span: Span,
}

#[derive(Debug)]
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
/// Unsupported characters are retained, one UTF-8 scalar per recovery step.
pub fn lex(source: Source<'_>) -> Lexed {
    let mut result = Lexed::default();
    let mut chars = source.text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        let kind = match ch {
            ';' => Kind::Semicolon,
            '-' if chars.peek().is_some_and(|&(_, c)| c == '-') => {
                while chars.next_if(|&(_, c)| !matches!(c, '\r' | '\n')).is_some() {}
                Kind::Comment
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
                if word.eq_ignore_ascii_case("entity") {
                    Kind::Entity
                } else if word.eq_ignore_ascii_case("is") {
                    Kind::Is
                } else if word.eq_ignore_ascii_case("end") {
                    Kind::End
                } else {
                    Kind::Identifier
                }
            }
            _ => Kind::Unsupported,
        };
        let end = chars.peek().map_or(source.text.len(), |p| p.0);
        let span = Span {
            source: source.id,
            range: start..end,
        };
        if kind == Kind::Unsupported {
            result.diagnostics.push(Diagnostic {
                code: "DT0001",
                message: "unsupported character in the initial entity lexer",
                span: span.clone(),
            });
        }
        result.tokens.push(Token { kind, span });
    }
    result
}
