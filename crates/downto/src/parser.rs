//! First design-unit grammar: entity NAME is end [entity] [NAME] ;
use crate::{Diagnostic, Kind, Source, Span, Token, lex};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Entity<'a> {
    pub name: &'a str,
    /// From the opening keyword through the semicolon, including interior trivia.
    pub span: Span,
}

#[derive(Debug, Default)]
pub struct Parsed<'a> {
    pub text: &'a str,
    /// All original tokens, even when no unit could be recognized.
    pub tokens: Vec<Token>,
    /// Synthetic zero-width tokens kept separate for exact reconstruction.
    pub missing: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
    /// Complete declarations in source order.
    pub entities: Vec<Entity<'a>>,
    pub(crate) names: HashMap<String, Vec<usize>>,
}

impl<'a> Parsed<'a> {
    /// Return all matches. Project-level analysis decides duplicate legality.
    pub fn lookup(&self, name: &str) -> impl Iterator<Item = &Entity<'a>> {
        self.names
            .get(&name.to_ascii_lowercase())
            .into_iter()
            .flatten()
            .map(|&i| &self.entities[i])
    }
}

struct Parser<'a> {
    source: Source<'a>,
    result: Parsed<'a>,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn current(&self) -> Option<Kind> {
        self.result.tokens.get(self.pos).map(|t| t.kind)
    }

    fn advance(&mut self) -> Span {
        let span = self.result.tokens[self.pos].span.clone();
        self.pos += 1;
        self.skip_trivia();
        span
    }

    fn skip_trivia(&mut self) {
        while matches!(self.current(), Some(Kind::Comment | Kind::Whitespace)) {
            self.pos += 1
        }
    }

    fn expect(&mut self, kind: Kind, message: &'static str) -> Option<Span> {
        if self.current() == Some(kind) {
            return Some(self.advance());
        }
        let at = self
            .result
            .tokens
            .get(self.pos)
            .map_or(self.source.text.len(), |t| t.span.range.start);
        let span = Span {
            source: self.source.id,
            range: at..at,
        };
        self.result.missing.push(Token {
            kind,
            span: span.clone(),
        });
        self.result.diagnostics.push(Diagnostic {
            code: "DT0101",
            message,
            span,
        });
        None
    }

    // An opening keyword after a missing semicolon can look like a closing one.
    fn starts_header(&self) -> bool {
        let mut ahead = self.result.tokens[self.pos..]
            .iter()
            .map(|t| t.kind)
            .filter(|k| !matches!(k, Kind::Comment | Kind::Whitespace));
        ahead.next() == Some(Kind::Entity)
            && ahead.next() == Some(Kind::Identifier)
            && ahead.next() == Some(Kind::Is)
    }

    fn entity(&mut self) -> Option<Entity<'a>> {
        let mut span = self.advance();
        let id = self.expect(Kind::Identifier, "expected entity name")?;
        let name = &self.source.text[id.range];
        self.expect(Kind::Is, "expected 'is'")?;
        self.expect(Kind::End, "expected 'end' in simple entity")?;
        if self.current() == Some(Kind::Entity) && !self.starts_header() {
            self.advance();
        }
        if self.current() == Some(Kind::Identifier) {
            let closing = self.advance();
            if !name.eq_ignore_ascii_case(&self.source.text[closing.range.clone()]) {
                self.result.diagnostics.push(Diagnostic {
                    code: "DT0102",
                    message: "closing name differs from entity name",
                    span: closing,
                });
                return None;
            }
        }
        span.range.end = self.expect(Kind::Semicolon, "expected ';'")?.range.end;
        Some(Entity { name, span })
    }
}

pub fn parse(source: Source<'_>) -> Parsed<'_> {
    let lexed = lex(source);
    let mut parser = Parser {
        source,
        pos: 0,
        result: Parsed {
            text: source.text,
            tokens: lexed.tokens,
            diagnostics: lexed.diagnostics,
            ..Parsed::default()
        },
    };
    parser.skip_trivia();
    while let Some(kind) = parser.current() {
        if kind == Kind::Entity {
            if let Some(entity) = parser.entity() {
                let result = &mut parser.result;
                result
                    .names
                    .entry(entity.name.to_ascii_lowercase())
                    .or_default()
                    .push(result.entities.len());
                result.entities.push(entity);
                continue;
            }
        } else {
            let span = parser.advance();
            if kind != Kind::Unsupported {
                parser.result.diagnostics.push(Diagnostic {
                    code: "DT0100",
                    message: "expected entity declaration",
                    span,
                });
            }
        }
        // Both branches consumed at least one token. Skip stray closing keywords.
        while parser.current().is_some() && !parser.starts_header() {
            parser.advance();
        }
    }
    parser
        .result
        .diagnostics
        .sort_by_key(|d| d.span.range.start);
    parser.result
}
