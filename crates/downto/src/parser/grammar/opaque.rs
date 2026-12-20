//! Statement parts and configuration bodies kept as balanced token runs.
//!
//! The scanner tracks every construct that owns an `end`: processes, blocks,
//! generates and their 2008 alternatives, if, case and loop statements,
//! record, physical and protected type definitions, component declarations and
//! subprogram bodies. The region ends at an `end` that closes nothing on the
//! stack, so the enclosing unit or subprogram finds its own `end`.
use super::{at_hard_boundary, at_unit_header, code};
use crate::Kind;
use crate::parser::core::Parser;
use crate::syntax::SyntaxKind;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Construct {
    Process,
    Block,
    /// `generate`, or an `if`/`case` that became one.
    Generate,
    /// Sequential `if`. `then` marks the statement form.
    If {
        then: bool,
    },
    /// Sequential `case`. `is` marks the statement form.
    Case {
        is: bool,
    },
    Loop,
    Units,
    Record,
    Protected,
    Component,
    Subprogram,
}

impl Construct {
    /// Whether `end keyword` closes this construct.
    fn closed_by(self, keyword: Kind) -> bool {
        use Kind::*;
        matches!(
            (self, keyword),
            (Construct::Process, Process | Postponed)
                | (Construct::Block, Block)
                | (Construct::Generate, Generate)
                | (Construct::If { .. }, If)
                | (Construct::Case { .. }, Case)
                | (Construct::Loop, Loop)
                | (Construct::Units, Units)
                | (Construct::Record, Record)
                | (Construct::Protected, Protected)
                | (Construct::Component, Component)
                | (Construct::Subprogram, Function | Procedure)
        )
    }
}

const CLOSING_KEYWORDS: &[Kind] = &[
    Kind::Process,
    Kind::Postponed,
    Kind::Block,
    Kind::Generate,
    Kind::If,
    Kind::Case,
    Kind::Loop,
    Kind::Units,
    Kind::Record,
    Kind::Protected,
    Kind::Component,
    Kind::Function,
    Kind::Procedure,
];

/// Tokens after `is` that begin a subprogram body rather than an interface default.
fn begins_body(kind: Option<Kind>) -> bool {
    use Kind::*;
    matches!(
        kind,
        Some(
            Begin
                | Type
                | Subtype
                | Constant
                | Variable
                | Shared
                | Signal
                | File
                | Alias
                | Attribute
                | Use
                | Group
                | Function
                | Procedure
                | Pure
                | Impure
                | Package
        )
    )
}

/// Consume statements up to the `end` of the enclosing construct. Returns
/// false after reporting a construct left open at a unit boundary or the end
/// of input.
pub(super) fn opaque_statements(p: &mut Parser<'_>) -> bool {
    let m = p.start();
    let mut stack: Vec<(Construct, Range<usize>)> = Vec::new();
    // Parenthesis depth of each `function`/`procedure` awaiting `is` or `;`.
    let mut pending: Vec<usize> = Vec::new();
    let mut parens = 0usize;
    // After `elsif`/`else` inside a generate, the next `generate` is an alternative.
    let mut alternative = false;
    while let Some(k) = p.current() {
        if at_hard_boundary(p) || (stack.is_empty() && at_unit_header(p, true)) {
            break;
        }
        let range = p.current_range();
        match k {
            Kind::End => {
                let next = p.nth(1);
                if stack.is_empty() {
                    break;
                }
                if let Some(keyword) = next.filter(|k| CLOSING_KEYWORDS.contains(k)) {
                    if let Some(at) = stack.iter().rposition(|(c, _)| c.closed_by(keyword)) {
                        stack.truncate(at);
                    }
                    p.bump();
                    p.bump();
                    if keyword == Kind::Postponed {
                        p.eat(Kind::Process);
                    }
                    continue;
                }
                match stack.last() {
                    Some((Construct::Subprogram, _)) => {
                        stack.pop();
                    }
                    // `end [alternative_label];` inside an if or case generate.
                    Some((Construct::Generate, _)) => {}
                    // Only a subprogram or a generate alternative ends with a bare
                    // `end`. Leave other constructs open so the report names them.
                    _ if at_unit_keyword(next) => break,
                    _ => {}
                }
            }
            Kind::Process | Kind::Block | Kind::Loop | Kind::Record => {
                let c = match k {
                    Kind::Process => Construct::Process,
                    Kind::Block => Construct::Block,
                    Kind::Loop => Construct::Loop,
                    _ => Construct::Record,
                };
                stack.push((c, range));
            }
            // Entity classes in attribute specifications follow a colon.
            Kind::Units | Kind::Component if p.previous() != Some(Kind::Colon) => {
                let c = if k == Kind::Units {
                    Construct::Units
                } else {
                    Construct::Component
                };
                stack.push((c, range));
            }
            Kind::Protected => stack.push((Construct::Protected, range)),
            Kind::If => stack.push((Construct::If { then: false }, range)),
            Kind::Case => stack.push((Construct::Case { is: false }, range)),
            Kind::Then => {
                if let Some((Construct::If { then }, _)) = stack.last_mut() {
                    *then = true;
                }
            }
            Kind::Is => {
                if let Some((Construct::Case { is }, _)) = stack.last_mut() {
                    *is = true;
                }
                if pending.last() == Some(&parens) && begins_body(p.nth(1)) {
                    pending.pop();
                    stack.push((Construct::Subprogram, range));
                }
            }
            Kind::Generate => {
                if alternative {
                    alternative = false;
                } else {
                    match stack.last_mut() {
                        Some((
                            c @ (Construct::If { then: false } | Construct::Case { is: false }),
                            _,
                        )) => {
                            *c = Construct::Generate;
                        }
                        _ => stack.push((Construct::Generate, range)),
                    }
                }
            }
            Kind::Elsif | Kind::Else => {
                if matches!(stack.last(), Some((Construct::Generate, _))) {
                    alternative = true;
                }
            }
            Kind::Function | Kind::Procedure if p.previous() != Some(Kind::Colon) => {
                pending.push(parens);
            }
            Kind::Semicolon => {
                alternative = false;
                if pending.last() == Some(&parens) {
                    pending.pop();
                }
            }
            Kind::LeftParen => parens += 1,
            Kind::RightParen => {
                parens = parens.saturating_sub(1);
                while pending.last().is_some_and(|&d| d > parens) {
                    pending.pop();
                }
            }
            _ => {}
        }
        p.bump();
    }
    m.complete(p, SyntaxKind::OpaqueStatements);
    if let Some((_, range)) = stack.last() {
        p.report(
            code::SYNTAX,
            "construct is not closed before the end of the region",
            range.clone(),
        );
        return false;
    }
    true
}

fn at_unit_keyword(kind: Option<Kind>) -> bool {
    matches!(
        kind,
        Some(
            Kind::Entity | Kind::Architecture | Kind::Package | Kind::Configuration | Kind::Context
        )
    )
}

/// Configuration items and the block configuration, through the `end` that
/// closes the configuration declaration. Nested `for ... end for` pairs are balanced.
pub(super) fn opaque_configuration(p: &mut Parser<'_>) -> bool {
    let m = p.start();
    let mut open: Vec<Range<usize>> = Vec::new();
    while let Some(k) = p.current() {
        if at_hard_boundary(p) || (open.is_empty() && at_unit_header(p, true)) {
            break;
        }
        match k {
            Kind::End if p.nth_at(1, Kind::For) => {
                open.pop();
                p.bump();
            }
            Kind::End if open.is_empty() => break,
            Kind::For => open.push(p.current_range()),
            _ => {}
        }
        p.bump();
    }
    m.complete(p, SyntaxKind::OpaqueConfiguration);
    if let Some(range) = open.last() {
        p.report(
            code::SYNTAX,
            "block configuration is not closed",
            range.clone(),
        );
        return false;
    }
    true
}
