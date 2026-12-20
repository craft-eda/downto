//! Lowering of entity and package declarations to the subset that `check`
//! binds (DT3.1, DT3.2). Declarations with syntax errors are skipped silently.
//! Valid constructs outside the subset are counted per design unit and
//! reported once, at the first of them, with DT0307.
use super::{Bounds, DeclKind, Declaration, Direction, ExprKind, Initializer, Name};
use crate::syntax::ast::{self, AstNode, LibraryUnit};
use crate::syntax::{SyntaxKind, SyntaxNode};
use crate::{Diagnostic, Kind, SourceId, Span};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, OnceLock, PoisonError};

const UNSUPPORTED: &str = "DT0307";

pub(super) fn unsupported(
    out: &mut Vec<Diagnostic>,
    source: SourceId,
    node: &SyntaxNode,
    message: &'static str,
) {
    let range = node
        .first_significant_token()
        .map_or_else(|| node.text_range(), |t| t.text_range());
    out.push(diagnostic(source, UNSUPPORTED, message, range));
}

/// Replace the DT0307 diagnostics of one design unit by a single one at its
/// first construct outside the subset, stating how many there are. Literal
/// diagnostics pass through.
pub(super) fn summarize(diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let (outside, mut rest): (Vec<_>, Vec<_>) = diagnostics
        .into_iter()
        .partition(|d| d.code == UNSUPPORTED);
    if let Some(first) = outside.iter().min_by_key(|d| d.span.range.start) {
        rest.push(Diagnostic {
            message: count_message(outside.len()),
            ..first.clone()
        });
    }
    rest
}

/// Diagnostic messages are static. Each distinct count is formatted once.
fn count_message(count: usize) -> &'static str {
    if count == 1 {
        return "1 construct in this design unit is outside the checked subset";
    }
    static MESSAGES: OnceLock<Mutex<HashMap<usize, &'static str>>> = OnceLock::new();
    let mut messages = MESSAGES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    messages.entry(count).or_insert_with(|| {
        let text = format!("{count} constructs in this design unit are outside the checked subset");
        Box::leak(text.into_boxed_str())
    })
}

fn diagnostic(
    source: SourceId,
    code: &'static str,
    message: &'static str,
    range: Range<usize>,
) -> Diagnostic {
    Diagnostic {
        code,
        message,
        span: Span { source, range },
    }
}

/// Checked declarations of an indexed unit. Reports the unit's other contents.
/// `errors` holds the ranges of lexical and syntax diagnostics.
pub(super) fn lower(
    source: SourceId,
    unit: &LibraryUnit,
    errors: &[Range<usize>],
    out: &mut Vec<Diagnostic>,
) -> Vec<Declaration> {
    let erroneous = |node: &SyntaxNode| {
        let r = node.text_range();
        node.has_errors()
            || errors
                .iter()
                .any(|e| r.start <= e.start && e.start <= r.end)
    };
    let node = unit.syntax();
    match unit {
        LibraryUnit::Entity(_) | LibraryUnit::Package(_) => {}
        LibraryUnit::Architecture(_) | LibraryUnit::PackageBody(_) => {
            report_rest(source, node, &erroneous, out);
            return Vec::new();
        }
        _ => {
            unsupported(out, source, node, "design unit outside the checked subset");
            return Vec::new();
        }
    }
    let mut declarations = Vec::new();
    for child in node.children() {
        match child.kind() {
            SyntaxKind::DeclarativePart => {
                for decl in child.children() {
                    if erroneous(&decl) {
                        continue;
                    }
                    match declaration(source, &decl) {
                        Ok(d) => declarations.push(d),
                        Err(d) => out.push(d),
                    }
                }
            }
            SyntaxKind::GenericClause | SyntaxKind::PortClause | SyntaxKind::GenericMapAspect => {
                unsupported(out, source, &child, "interface outside the checked subset");
            }
            SyntaxKind::OpaqueStatements if child.first_significant_token().is_some() => {
                unsupported(out, source, &child, "statement outside the checked subset");
            }
            _ => {}
        }
    }
    declarations
}

/// Architectures and package bodies contribute no checked declarations.
fn report_rest(
    source: SourceId,
    node: &SyntaxNode,
    erroneous: &dyn Fn(&SyntaxNode) -> bool,
    out: &mut Vec<Diagnostic>,
) {
    for child in node.children() {
        match child.kind() {
            SyntaxKind::DeclarativePart => {
                for decl in child.children().filter(|d| !erroneous(d)) {
                    unsupported(out, source, &decl, "declaration outside the checked subset");
                }
            }
            SyntaxKind::OpaqueStatements if child.first_significant_token().is_some() => {
                unsupported(out, source, &child, "statement outside the checked subset");
            }
            _ => {}
        }
    }
}

type Lowered<T> = Result<T, Diagnostic>;

struct Lower {
    source: SourceId,
}

impl Lower {
    fn unsupported(&self, node: &SyntaxNode, message: &'static str) -> Diagnostic {
        let range = match node.kind() {
            // Report declarations at their keyword and expressions in full.
            k if is_declaration(k) => node
                .first_significant_token()
                .map_or_else(|| node.text_range(), |t| t.text_range()),
            _ => node.text_range(),
        };
        diagnostic(self.source, UNSUPPORTED, message, range)
    }
    fn span(&self, node: &SyntaxNode) -> Span {
        Span {
            source: self.source,
            range: node.text_range(),
        }
    }
    /// A basic identifier in a defining name or simple name.
    fn identifier(&self, node: &SyntaxNode) -> Option<Name> {
        let token = node
            .child_tokens()
            .find(|t| !t.kind().is_trivia())
            .filter(|t| t.kind() == Kind::Identifier)?;
        Some(Name {
            text: token.text().to_owned(),
            span: Span {
                source: self.source,
                range: token.text_range(),
            },
        })
    }
    /// A type mark that is one basic identifier, without resolution or constraint.
    fn plain_mark(&self, subtype: Option<ast::SubtypeIndication>) -> Option<Name> {
        let s = subtype?;
        if s.resolution().is_some() || s.constraint().is_some() {
            return None;
        }
        let mark = s.type_mark()?;
        (mark.kind() == SyntaxKind::SimpleName)
            .then(|| self.identifier(&mark))
            .flatten()
    }
}

fn is_declaration(kind: SyntaxKind) -> bool {
    !matches!(
        kind,
        SyntaxKind::Literal
            | SyntaxKind::PhysicalLiteral
            | SyntaxKind::SimpleName
            | SyntaxKind::OperatorSymbol
            | SyntaxKind::SelectedName
            | SyntaxKind::AttributeName
            | SyntaxKind::Application
            | SyntaxKind::QualifiedExpr
            | SyntaxKind::ExternalName
            | SyntaxKind::ParenExpr
            | SyntaxKind::Aggregate
            | SyntaxKind::Allocator
            | SyntaxKind::PrefixExpr
            | SyntaxKind::BinaryExpr
            | SyntaxKind::RangeExpr
    )
}

const DECLARATION: &str = "declaration outside the checked subset";

fn declaration(source: SourceId, node: &SyntaxNode) -> Lowered<Declaration> {
    let l = Lower { source };
    let outside = || l.unsupported(node, DECLARATION);
    let single = |list: Option<ast::IdentifierList>| -> Option<Name> {
        let list = list?;
        let mut names = list.names();
        let first = names.next()?;
        if names.next().is_some() {
            return None;
        }
        l.identifier(first.syntax())
    };
    match node.kind() {
        SyntaxKind::ConstantDeclaration => {
            let c = ast::ConstantDeclaration::cast(node.clone()).ok_or_else(outside)?;
            let name = single(c.names()).ok_or_else(outside)?;
            let mark = l.plain_mark(c.subtype()).ok_or_else(outside)?;
            let init = c.initializer().ok_or_else(outside)?;
            Ok(Declaration {
                name,
                kind: DeclKind::Constant {
                    mark,
                    initializer: l.initializer(init)?,
                },
            })
        }
        SyntaxKind::TypeDeclaration => {
            let t = ast::TypeDeclaration::cast(node.clone()).ok_or_else(outside)?;
            let name = t
                .name()
                .and_then(|n| l.identifier(n.syntax()))
                .ok_or_else(outside)?;
            let definition = t.definition().ok_or_else(outside)?;
            let kind = if let Some(r) = ast::RangeTypeDefinition::cast(definition.clone()) {
                DeclKind::Integer(l.bounds(r.range()).ok_or_else(outside)??)
            } else if let Some(a) = ast::ArrayTypeDefinition::cast(definition) {
                let mut ranges = a
                    .index_constraint()
                    .ok_or_else(outside)?
                    .ranges()
                    .collect::<Vec<_>>();
                if ranges.len() != 1 {
                    return Err(outside());
                }
                let index = l.bounds(ranges.pop()).ok_or_else(outside)??;
                let element = l.plain_mark(a.element()).ok_or_else(outside)?;
                DeclKind::Array { index, element }
            } else {
                return Err(outside());
            };
            Ok(Declaration { name, kind })
        }
        SyntaxKind::SubtypeDeclaration => {
            let s = ast::SubtypeDeclaration::cast(node.clone()).ok_or_else(outside)?;
            let name = s
                .name()
                .and_then(|n| l.identifier(n.syntax()))
                .ok_or_else(outside)?;
            let indication = s.subtype().ok_or_else(outside)?;
            if indication.resolution().is_some() {
                return Err(outside());
            }
            let mark = indication
                .type_mark()
                .filter(|m| m.kind() == SyntaxKind::SimpleName);
            let parent = mark.and_then(|m| l.identifier(&m)).ok_or_else(outside)?;
            let constraint = match indication.constraint() {
                None => None,
                Some(c) => {
                    let c = ast::RangeConstraint::cast(c).ok_or_else(outside)?;
                    Some(l.bounds(c.range()).ok_or_else(outside)??)
                }
            };
            Ok(Declaration {
                name,
                kind: DeclKind::Subtype { parent, constraint },
            })
        }
        SyntaxKind::SubprogramDeclaration => {
            let spec = ast::SubprogramDeclaration::cast(node.clone())
                .and_then(|d| d.specification())
                .ok_or_else(outside)?;
            if !spec.is_function() || spec.is_impure() || spec.has_header() {
                return Err(outside());
            }
            let name = spec
                .name()
                .and_then(|n| l.identifier(n.syntax()))
                .ok_or_else(outside)?;
            let parameter = match spec.parameters() {
                None => None,
                Some(list) => {
                    let mut interfaces = list.interfaces();
                    let only = interfaces.next().ok_or_else(outside)?;
                    if interfaces.next().is_some() {
                        return Err(outside());
                    }
                    let i = ast::InterfaceObjectDeclaration::cast(only).ok_or_else(outside)?;
                    let plain = matches!(i.class(), None | Some(Kind::Constant))
                        && matches!(i.mode(), None | Some(Kind::In))
                        && !i.has_default()
                        && single(i.names()).is_some();
                    if !plain {
                        return Err(outside());
                    }
                    Some(l.plain_mark(i.subtype()).ok_or_else(outside)?)
                }
            };
            let result = spec
                .return_type()
                .filter(|r| r.kind() == SyntaxKind::SimpleName)
                .and_then(|r| l.identifier(&r))
                .ok_or_else(outside)?;
            Ok(Declaration {
                name,
                kind: DeclKind::Function { parameter, result },
            })
        }
        _ => Err(outside()),
    }
}

impl Lower {
    /// `left to|downto right` with signed decimal bounds. None means outside the subset.
    fn bounds(&self, range: Option<SyntaxNode>) -> Option<Lowered<Bounds>> {
        let r = ast::RangeExpr::cast(range?)?;
        let direction = match r.direction()?.kind() {
            Kind::To => Direction::To,
            _ => Direction::Downto,
        };
        let left = self.number(r.left()?)?;
        let right = self.number(r.right()?)?;
        Some(left.and_then(|left| {
            Ok(Bounds {
                left,
                direction,
                right: right?,
            })
        }))
    }

    /// `[sign] decimal_literal` as a signed 64-bit value.
    fn number(&self, node: SyntaxNode) -> Option<Lowered<i64>> {
        let (minus, literal) = match node.kind() {
            SyntaxKind::Literal => (false, node.clone()),
            SyntaxKind::PrefixExpr => {
                let p = ast::PrefixExpr::cast(node.clone())?;
                let minus = match p.op()?.kind() {
                    Kind::Minus => true,
                    Kind::Plus => false,
                    _ => return None,
                };
                let operand = p.operand().filter(|o| o.kind() == SyntaxKind::Literal)?;
                (minus, operand)
            }
            _ => return None,
        };
        let token = ast::Literal::cast(literal.clone())?.token()?;
        if token.kind() != Kind::DecimalLiteral {
            return None;
        }
        Some(self.literal(&literal).and_then(|value| {
            let value = i128::from(value);
            i64::try_from(if minus { -value } else { value })
                .map_err(|_| diagnostic(self.source, "DT0103", OUT_OF_RANGE, node.text_range()))
        }))
    }

    /// Value of an integer decimal literal.
    fn literal(&self, node: &SyntaxNode) -> Lowered<u64> {
        let text = node.text();
        integer_value(text.trim()).map_err(|e| {
            let (code, message) = match e {
                Real => (
                    "DT0105",
                    "expected an integer literal, found a real literal",
                ),
                Overflow => ("DT0103", OUT_OF_RANGE),
            };
            diagnostic(self.source, code, message, node.text_range())
        })
    }

    /// Postorder expression arena, built without recursion.
    fn initializer(&self, root: SyntaxNode) -> Lowered<Initializer> {
        enum Work {
            Visit(SyntaxNode, bool),
            Unary(Kind, Span),
            Binary(Kind, Span),
            Group(Span),
            Apply(Name, Span),
        }
        const EXPRESSION: &str = "expression outside the checked subset";
        let mut e = Initializer::default();
        let mut work = vec![Work::Visit(root, false)];
        let mut done: Vec<usize> = Vec::new();
        while let Some(item) = work.pop() {
            match item {
                Work::Visit(node, negative) => {
                    let outside = || self.unsupported(&node, EXPRESSION);
                    let span = self.span(&node);
                    match node.kind() {
                        SyntaxKind::Literal => {
                            let token = ast::Literal::cast(node.clone()).and_then(|l| l.token());
                            if token.map(|t| t.kind()) != Some(Kind::DecimalLiteral) {
                                return Err(outside());
                            }
                            let value = self.literal(&node)?;
                            if value > i64::MAX as u64 + u64::from(negative) {
                                return Err(diagnostic(
                                    self.source,
                                    "DT0103",
                                    OUT_OF_RANGE,
                                    span.range,
                                ));
                            }
                            done.push(e.push(span, ExprKind::Decimal(value)));
                        }
                        SyntaxKind::SimpleName => {
                            let name = self.identifier(&node).ok_or_else(outside)?;
                            done.push(e.push(span, ExprKind::Name(name)));
                        }
                        SyntaxKind::ParenExpr => {
                            let inner = ast::ParenExpr::cast(node.clone())
                                .and_then(|p| p.expr())
                                .ok_or_else(outside)?;
                            work.push(Work::Group(span));
                            work.push(Work::Visit(inner, false));
                        }
                        SyntaxKind::PrefixExpr => {
                            let p = ast::PrefixExpr::cast(node.clone()).ok_or_else(outside)?;
                            let op = p.op().map(|t| t.kind()).ok_or_else(outside)?;
                            if !matches!(op, Kind::Plus | Kind::Minus | Kind::Abs) {
                                return Err(outside());
                            }
                            work.push(Work::Unary(op, span));
                            work.push(Work::Visit(
                                p.operand().ok_or_else(outside)?,
                                op == Kind::Minus,
                            ));
                        }
                        SyntaxKind::BinaryExpr => {
                            let b = ast::BinaryExpr::cast(node.clone()).ok_or_else(outside)?;
                            let op = b.op().map(|t| t.kind()).ok_or_else(outside)?;
                            use Kind::*;
                            if !matches!(op, Plus | Minus | Star | Slash | Mod | Rem | Power) {
                                return Err(outside());
                            }
                            // A leading minus reaches the first primary of its term.
                            let inherit =
                                negative && matches!(op, Star | Slash | Mod | Rem | Power);
                            work.push(Work::Binary(op, span));
                            work.push(Work::Visit(b.rhs().ok_or_else(outside)?, false));
                            work.push(Work::Visit(b.lhs().ok_or_else(outside)?, inherit));
                        }
                        SyntaxKind::Application => {
                            let a = ast::Application::cast(node.clone()).ok_or_else(outside)?;
                            let prefix = a
                                .prefix()
                                .filter(|p| p.kind() == SyntaxKind::SimpleName)
                                .and_then(|p| self.identifier(&p))
                                .ok_or_else(outside)?;
                            let mut elements = a
                                .arguments()
                                .ok_or_else(outside)?
                                .elements()
                                .collect::<Vec<_>>();
                            let argument = match elements.pop() {
                                Some(only)
                                    if elements.is_empty()
                                        && only.formal().is_none()
                                        && !only.is_open() =>
                                {
                                    only.actual().ok_or_else(outside)?
                                }
                                _ => return Err(outside()),
                            };
                            if matches!(
                                argument.kind(),
                                SyntaxKind::RangeExpr | SyntaxKind::SubtypeIndication
                            ) {
                                return Err(outside());
                            }
                            work.push(Work::Apply(prefix, span));
                            work.push(Work::Visit(argument, false));
                        }
                        _ => return Err(outside()),
                    }
                }
                Work::Unary(op, span) => {
                    let operand = done.pop().expect("operand lowered");
                    done.push(e.push(span, ExprKind::Unary { op, operand }));
                }
                Work::Binary(op, span) => {
                    let right = done.pop().expect("right operand lowered");
                    let left = done.pop().expect("left operand lowered");
                    done.push(e.push(span, ExprKind::Binary { op, left, right }));
                }
                Work::Group(span) => {
                    let inner = done.pop().expect("group lowered");
                    done.push(e.push(span, ExprKind::Group(inner)));
                }
                Work::Apply(prefix, span) => {
                    let argument = done.pop().expect("argument lowered");
                    done.push(e.push(span, ExprKind::Apply { prefix, argument }));
                }
            }
        }
        Ok(e)
    }
}

const OUT_OF_RANGE: &str = "integer outside supported signed 64-bit range";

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
