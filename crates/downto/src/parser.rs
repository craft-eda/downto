//! Simple design units and their explicit context clauses.
use crate::{Diagnostic, Kind, Source, Span, Token, lex};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Entity<'a> {
    pub name: &'a str,
    /// From the opening keyword through the semicolon, including interior trivia.
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseClause {
    pub library: Name,
    pub package: Name,
    /// None imports all exported members.
    pub member: Option<Name>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Decimal(u64),
    Name(Name),
    Apply { prefix: Name, argument: usize },
    Group(usize),
    Unary { op: Kind, operand: usize },
    Binary { op: Kind, left: usize, right: usize },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprNode {
    pub kind: ExprKind,
    pub span: Span,
}

/// Postorder arena. Child indices always precede the parent. The root is last.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Initializer {
    pub nodes: Vec<ExprNode>,
}
impl Initializer {
    fn push(&mut self, span: Span, kind: ExprKind) -> usize {
        let id = self.nodes.len();
        self.nodes.push(ExprNode { span, kind });
        id
    }
    fn binary(&mut self, left: usize, op: Kind, right: usize) -> usize {
        let mut span = self.nodes[left].span.clone();
        span.range.end = self.nodes[right].span.range.end;
        self.push(span, ExprKind::Binary { op, left, right })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    To,
    Downto,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub left: i64,
    pub direction: Direction,
    pub right: i64,
}
impl Bounds {
    pub fn is_null(self) -> bool {
        match self.direction {
            Direction::To => self.left > self.right,
            Direction::Downto => self.left < self.right,
        }
    }
    pub fn contains(self, n: i64) -> bool {
        match self.direction {
            Direction::To => (self.left..=self.right).contains(&n),
            Direction::Downto => (self.right..=self.left).contains(&n),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub name: Name,
    pub kind: DeclKind,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclKind {
    Integer(Bounds),
    Subtype {
        parent: Name,
        constraint: Option<Bounds>,
    },
    Array {
        index: Bounds,
        element: Name,
    },
    Function {
        parameter: Option<Name>,
        result: Name,
    },
    Constant {
        mark: Name,
        initializer: Initializer,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitKind {
    Entity,
    Architecture,
    Package,
    PackageBody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub kind: UnitKind,
    pub name: String,
    pub name_span: Span,
    /// Opening keyword through final semicolon, excluding context.
    pub span: Span,
    /// Optional library prefix on an architecture's entity target.
    pub entity_library: Option<Name>,
    pub entity: Option<Name>,
    pub libraries: Vec<Name>,
    pub uses: Vec<UseClause>,
    pub declarations: Vec<Declaration>,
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
    pub units: Vec<Unit>,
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
    /// Tokens covered by a lexical diagnostic, aligned with `result.tokens`.
    malformed: Vec<bool>,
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
        while self.current().is_some_and(Kind::is_trivia) {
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
        // The lexer already reported a malformed token here.
        if self.malformed.get(self.pos) == Some(&true) {
            return None;
        }
        self.result.diagnostics.push(Diagnostic {
            code: "DT0101",
            message,
            span,
        });
        None
    }

    fn take(&mut self, k: Kind) -> bool {
        if self.current() == Some(k) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn name(&mut self) -> Option<Name> {
        // The lexer already reported a malformed identifier.
        if self.current() == Some(Kind::Identifier) && self.malformed[self.pos] {
            return None;
        }
        let span = self.expect(Kind::Identifier, "expected a basic identifier")?;
        Some(Name {
            text: self.source.text[span.range.clone()].to_owned(),
            span,
        })
    }

    // Distinguish a closing keyword from the next header after a missing ';'.
    fn starts_header(&self) -> bool {
        use Kind::*;
        let mut ahead = self.result.tokens[self.pos..]
            .iter()
            .map(|t| t.kind)
            .filter(|k| !k.is_trivia())
            .peekable();
        let Some(keyword) = ahead.next() else {
            return false;
        };
        match keyword {
            Use | Library => return true,
            Package => {
                ahead.next_if_eq(&Body);
            }
            Entity | Architecture => {}
            _ => return false,
        }
        ahead.next() == Some(Identifier)
            && ahead.next() == Some(if keyword == Architecture { Of } else { Is })
    }

    fn number(&mut self) -> Option<(i64, Span)> {
        let start = self.result.tokens.get(self.pos).map(|t| t.span.range.start);
        let minus = self.take(Kind::Minus);
        if !minus {
            self.take(Kind::Plus);
        }
        if self.current() != Some(Kind::DecimalLiteral) {
            self.expect(Kind::DecimalLiteral, "expected decimal integer");
            return None;
        }
        let (value, mut span) = self.literal()?;
        span.range.start = start?;
        let value = i128::from(value);
        match i64::try_from(if minus { -value } else { value }) {
            Ok(n) => Some((n, span)),
            Err(_) => {
                self.result.diagnostics.push(Diagnostic {
                    span,
                    code: "DT0103",
                    message: "integer outside supported signed 64-bit range",
                });
                None
            }
        }
    }
    fn bounds(&mut self) -> Option<Bounds> {
        let left = self.number()?.0;
        let direction = if self.take(Kind::Downto) {
            Direction::Downto
        } else {
            self.expect(Kind::To, "expected 'to' or 'downto'")?;
            Direction::To
        };
        let right = self.number()?.0;
        Some(Bounds {
            left,
            direction,
            right,
        })
    }
    fn initializer(&mut self) -> Option<Initializer> {
        let mut expr = Initializer::default();
        self.sum(&mut expr, 0)?;
        Some(expr)
    }

    // VHDL permits a leading sign on the first term of a simple expression.
    fn sum(&mut self, e: &mut Initializer, depth: usize) -> Option<usize> {
        use Kind::*;
        if depth >= 64 {
            self.result.diagnostics.push(Diagnostic {
                span: self.result.tokens[self.pos - 1].span.clone(),
                code: "DT0104",
                message: "expression nesting limit exceeded",
            });
            return None;
        }
        let sign = self
            .current()
            .filter(|k| matches!(k, Plus | Minus))
            .map(|k| (k, self.advance()));
        let mut lhs = self.term(e, depth, sign.as_ref().is_some_and(|(k, _)| *k == Minus))?;
        if let Some((op, mut span)) = sign {
            span.range.end = e.nodes[lhs].span.range.end;
            lhs = e.push(span, ExprKind::Unary { op, operand: lhs });
        }
        while let Some(op @ (Plus | Minus)) = self.current() {
            self.advance();
            let rhs = self.term(e, depth, false)?;
            lhs = e.binary(lhs, op, rhs);
        }
        Some(lhs)
    }
    fn term(&mut self, e: &mut Initializer, depth: usize, negative: bool) -> Option<usize> {
        use Kind::*;
        let mut lhs = self.factor(e, depth, negative)?;
        while let Some(op @ (Star | Slash | Mod | Rem)) = self.current() {
            self.advance();
            let rhs = self.factor(e, depth, false)?;
            lhs = e.binary(lhs, op, rhs);
        }
        Some(lhs)
    }
    fn factor(&mut self, e: &mut Initializer, depth: usize, negative: bool) -> Option<usize> {
        if self.current() == Some(Kind::Abs) {
            let mut span = self.advance();
            let operand = self.primary(e, depth, false)?;
            span.range.end = e.nodes[operand].span.range.end;
            return Some(e.push(
                span,
                ExprKind::Unary {
                    op: Kind::Abs,
                    operand,
                },
            ));
        }
        let lhs = self.primary(e, depth, negative)?;
        if self.take(Kind::Power) {
            let rhs = self.primary(e, depth, false)?;
            return Some(e.binary(lhs, Kind::Power, rhs));
        }
        Some(lhs)
    }
    fn primary(&mut self, e: &mut Initializer, depth: usize, negative: bool) -> Option<usize> {
        if self.current() == Some(Kind::DecimalLiteral) {
            let (value, span) = self.literal()?;
            if value > i64::MAX as u64 + u64::from(negative) {
                return self.large_literal(span);
            }
            return Some(e.push(span, ExprKind::Decimal(value)));
        }
        let (mut span, prefix) = if self.current() == Some(Kind::LeftParen) {
            (self.advance(), None)
        } else {
            let name = self.name()?;
            if !self.take(Kind::LeftParen) {
                return Some(e.push(name.span.clone(), ExprKind::Name(name)));
            }
            (name.span.clone(), Some(name))
        };
        let argument = self.sum(e, depth + 1)?;
        span.range.end = self.expect(Kind::RightParen, "expected ')'")?.range.end;
        let kind = match prefix {
            Some(prefix) => ExprKind::Apply { prefix, argument },
            None => ExprKind::Group(argument),
        };
        Some(e.push(span, kind))
    }
    /// Value of the current integer decimal literal, which is consumed.
    fn literal(&mut self) -> Option<(u64, Span)> {
        let malformed = self.malformed[self.pos];
        let span = self.advance();
        if malformed {
            return None;
        }
        match integer_value(&self.source.text[span.range.clone()]) {
            Ok(value) => return Some((value, span)),
            Err(Real) => self.result.diagnostics.push(Diagnostic {
                span,
                code: "DT0105",
                message: "expected an integer literal, found a real literal",
            }),
            Err(Overflow) => {
                self.large_literal(span);
            }
        }
        None
    }
    fn large_literal(&mut self, span: Span) -> Option<usize> {
        self.result.diagnostics.push(Diagnostic {
            span,
            code: "DT0103",
            message: "integer outside supported signed 64-bit range",
        });
        None
    }
    fn declaration(&mut self) -> Option<Declaration> {
        use Kind::*;
        let keyword = self.current()?;
        self.advance();
        let name = self.name()?;
        let kind = match keyword {
            Constant => {
                self.expect(Colon, "expected ':' after constant name")?;
                let mark = self.name()?;
                self.expect(Assign, "expected ':='")?;
                DeclKind::Constant {
                    mark,
                    initializer: self.initializer()?,
                }
            }
            Type => {
                self.expect(Is, "expected 'is'")?;
                if self.take(Array) {
                    self.expect(LeftParen, "expected '('")?;
                    let index = self.bounds()?;
                    self.expect(RightParen, "expected ')'")?;
                    self.expect(Of, "expected 'of'")?;
                    DeclKind::Array {
                        index,
                        element: self.name()?,
                    }
                } else {
                    self.expect(Range, "expected 'range' or 'array'")?;
                    DeclKind::Integer(self.bounds()?)
                }
            }
            Subtype => {
                self.expect(Is, "expected 'is'")?;
                let parent = self.name()?;
                let constraint = if self.take(Range) {
                    Some(self.bounds()?)
                } else {
                    None
                };
                DeclKind::Subtype { parent, constraint }
            }
            Function => {
                let parameter = if self.take(LeftParen) {
                    self.name()?;
                    self.expect(Colon, "expected ':' after parameter")?;
                    let mark = self.name()?;
                    self.expect(RightParen, "expected ')'")?;
                    Some(mark)
                } else {
                    None
                };
                self.expect(Return, "expected 'return'")?;
                DeclKind::Function {
                    parameter,
                    result: self.name()?,
                }
            }
            _ => unreachable!(),
        };
        self.expect(Semicolon, "expected ';' after declaration")?;
        Some(Declaration { name, kind })
    }

    fn unit(&mut self) -> Option<Unit> {
        use Kind::*;
        let mut libraries = Vec::new();
        let mut uses = Vec::new();
        while let Some(kind @ (Library | Use)) = self.current() {
            let mut span = self.advance();
            let library = self.name()?;
            if kind == Library {
                libraries.push(library);
                while self.take(Comma) {
                    libraries.push(self.name()?);
                }
                self.expect(Semicolon, "expected ';' after library clause")?;
            } else {
                self.expect(Dot, "expected '.' after library name")?;
                let package = self.name()?;
                self.expect(Dot, "expected '.' after package name")?;
                let member = if self.take(All) {
                    None
                } else {
                    Some(self.name()?)
                };
                span.range.end = self
                    .expect(Semicolon, "expected ';' after use clause")?
                    .range
                    .end;
                uses.push(UseClause {
                    library,
                    package,
                    member,
                    span,
                });
            }
        }
        let Some(keyword @ (Entity | Architecture | Package)) = self.current() else {
            let span = if let Some(k) = self.current() {
                // The lexer already reported invalid and malformed tokens.
                let reported = k == Invalid || self.malformed[self.pos];
                let span = self.advance();
                if reported {
                    return None;
                }
                span
            } else {
                let at = self.source.text.len();
                Span {
                    source: self.source.id,
                    range: at..at,
                }
            };
            self.result.diagnostics.push(Diagnostic {
                code: "DT0100",
                message: "expected design unit",
                span,
            });
            return None;
        };
        let mut span = self.advance();
        let kind = match keyword {
            Entity => UnitKind::Entity,
            Architecture => UnitKind::Architecture,
            _ if self.take(Body) => UnitKind::PackageBody,
            _ => UnitKind::Package,
        };
        let id = self.name()?;
        let mut entity_library = None;
        let mut entity = None;
        if kind == UnitKind::Architecture {
            self.expect(Of, "expected 'of'")?;
            let prefix = self.name()?;
            entity = Some(if self.take(Dot) {
                entity_library = Some(prefix);
                self.name()?
            } else {
                prefix
            });
        }
        self.expect(Is, "expected 'is'")?;
        let mut declarations = Vec::new();
        if matches!(kind, UnitKind::Entity | UnitKind::Package) {
            while matches!(self.current(), Some(Constant | Type | Subtype | Function)) {
                declarations.push(self.declaration()?);
            }
        }
        if kind == UnitKind::Architecture {
            self.expect(Begin, "expected 'begin'")?;
        }
        self.expect(End, "expected 'end' in design unit")?;
        if !self.starts_header() && self.take(keyword) && kind == UnitKind::PackageBody {
            self.expect(Body, "expected 'body'")?;
        }
        if self.current() == Some(Identifier) {
            let closing = self.advance();
            if !id
                .text
                .eq_ignore_ascii_case(&self.source.text[closing.range.clone()])
            {
                self.result.diagnostics.push(Diagnostic {
                    code: "DT0102",
                    message: "closing name differs from opening name",
                    span: closing,
                });
                return None;
            }
        }
        span.range.end = self.expect(Semicolon, "expected ';'")?.range.end;
        Some(Unit {
            kind,
            name: id.text,
            name_span: id.span,
            span,
            entity_library,
            entity,
            libraries,
            uses,
            declarations,
        })
    }
}

enum LiteralError {
    Real,
    Overflow,
}
use LiteralError::*;

/// Value of a decimal literal without fraction, including its exponent.
fn integer_value(text: &str) -> Result<u64, LiteralError> {
    let text = text.replace('_', "").to_ascii_lowercase();
    if text.contains('.') {
        return Err(Real);
    }
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa: u64 = mantissa.parse().map_err(|_| Overflow)?;
    let exponent: u32 = exponent
        .trim_start_matches('+')
        .parse()
        .map_err(|_| Overflow)?;
    if mantissa == 0 {
        return Ok(0);
    }
    10u64
        .checked_pow(exponent)
        .and_then(|scale| mantissa.checked_mul(scale))
        .ok_or(Overflow)
}

pub fn parse(source: Source<'_>) -> Parsed<'_> {
    let lexed = lex(source);
    let mut malformed = vec![false; lexed.tokens.len()];
    for d in &lexed.diagnostics {
        let i = lexed
            .tokens
            .partition_point(|t| t.span.range.end <= d.span.range.start);
        if let Some(flag) = malformed.get_mut(i) {
            *flag = true;
        }
    }
    let mut parser = Parser {
        source,
        pos: 0,
        malformed,
        result: Parsed {
            text: source.text,
            tokens: lexed.tokens,
            diagnostics: lexed.diagnostics,
            ..Parsed::default()
        },
    };
    parser.skip_trivia();

    while parser.current().is_some() {
        if let Some(unit) = parser.unit() {
            let result = &mut parser.result;
            if unit.kind == UnitKind::Entity {
                let name = &source.text[unit.name_span.range.clone()];
                result
                    .names
                    .entry(name.to_ascii_lowercase())
                    .or_default()
                    .push(result.entities.len());
                result.entities.push(Entity {
                    name,
                    span: unit.span.clone(),
                });
            }
            result.units.push(unit);
        } else {
            // unit consumed a context clause, a keyword or one invalid token.
            while parser.current().is_some() && !parser.starts_header() {
                parser.advance();
            }
        }
    }
    parser
        .result
        .diagnostics
        .sort_by_key(|d| d.span.range.start);
    parser.result
}
