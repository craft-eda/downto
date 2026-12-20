//! Expressions by precedence (LRM 9.1), aggregates, allocators, ranges and
//! association lists.
//!
//! From loosest to tightest: the condition operator `??` applied to a primary,
//! logical operators, relational operators, shift operators, the leading sign
//! and adding operators, multiplying operators, and finally `**`, `abs`, `not`
//! and unary logical operators. Each binary level is one loop that builds a
//! left-nested chain. Sequences the grammar forbids without parentheses are
//! parsed in the same shape and reported once with DT0106.
use super::code;
use super::names::{name, type_mark};
use super::types::{constraint, subtype_indication};
use crate::Kind;
use crate::parser::core::{CompletedMarker, Parser};
use crate::syntax::SyntaxKind;

fn is_logical(k: Kind) -> bool {
    matches!(
        k,
        Kind::And | Kind::Or | Kind::Xor | Kind::Nand | Kind::Nor | Kind::Xnor
    )
}
fn is_relational(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        Equal
            | NotEqual
            | Less
            | LessEqual
            | Greater
            | GreaterEqual
            | MatchEqual
            | MatchNotEqual
            | MatchLess
            | MatchLessEqual
            | MatchGreater
            | MatchGreaterEqual
    )
}
fn is_shift(k: Kind) -> bool {
    matches!(
        k,
        Kind::Sll | Kind::Srl | Kind::Sla | Kind::Sra | Kind::Rol | Kind::Ror
    )
}
fn is_adding(k: Kind) -> bool {
    matches!(k, Kind::Plus | Kind::Minus | Kind::Ampersand)
}
fn is_multiplying(k: Kind) -> bool {
    matches!(k, Kind::Star | Kind::Slash | Kind::Mod | Kind::Rem)
}
fn is_sign(k: Kind) -> bool {
    matches!(k, Kind::Plus | Kind::Minus)
}
/// Operators that apply to a single primary in a factor.
fn is_factor_prefix(k: Kind) -> bool {
    matches!(k, Kind::Abs | Kind::Not) || is_logical(k)
}

/// A full expression. Returns None after recording a missing or error node.
pub(super) fn expression(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if p.at(Kind::Condition) {
        let m = p.start();
        p.bump();
        factor_operand(p);
        let lhs = m.complete(p, SyntaxKind::PrefixExpr);
        if p.current().is_some_and(|k| {
            is_logical(k)
                || is_relational(k)
                || is_shift(k)
                || is_adding(k)
                || is_multiplying(k)
                || k == Kind::Power
        }) {
            p.error_token(
                code::PARENTHESES,
                "the condition operator applies to a primary; parenthesize the operand",
            );
            return Some(logical_tail(p, lhs));
        }
        return Some(lhs);
    }
    let lhs = relation(p)?;
    Some(logical_tail(p, lhs))
}

fn logical_tail(p: &mut Parser<'_>, mut lhs: CompletedMarker) -> CompletedMarker {
    let mut first: Option<Kind> = None;
    let mut reported = false;
    while let Some(op) = p.current().filter(|&k| is_logical(k)) {
        if let Some(previous) = first
            && !reported
        {
            if previous != op {
                reported = true;
                p.error_token(
                    code::PARENTHESES,
                    "parentheses are required to mix logical operators",
                );
            } else if matches!(op, Kind::Nand | Kind::Nor) {
                reported = true;
                p.error_token(
                    code::PARENTHESES,
                    "nand and nor are not associative; parenthesize",
                );
            }
        }
        first = Some(op);
        let m = lhs.precede(p);
        p.bump();
        relation(p);
        lhs = m.complete(p, SyntaxKind::BinaryExpr);
    }
    lhs
}

/// Relational and shift levels: one optional operator, no chaining.
fn non_associative(
    p: &mut Parser<'_>,
    is_op: fn(Kind) -> bool,
    operand: fn(&mut Parser<'_>) -> Option<CompletedMarker>,
    message: &'static str,
) -> Option<CompletedMarker> {
    let mut lhs = operand(p)?;
    let mut count = 0;
    while p.current().is_some_and(is_op) {
        if count == 1 {
            p.error_token(code::PARENTHESES, message);
        }
        count += 1;
        let m = lhs.precede(p);
        p.bump();
        operand(p);
        lhs = m.complete(p, SyntaxKind::BinaryExpr);
    }
    Some(lhs)
}

fn relation(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    non_associative(
        p,
        is_relational,
        shift_expression,
        "relational operators are not associative; parenthesize",
    )
}

fn shift_expression(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    non_associative(
        p,
        is_shift,
        simple_expression,
        "shift operators are not associative; parenthesize",
    )
}

/// `[sign] term {adding_operator term}`. The sign applies to the first term.
pub(super) fn simple_expression(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let mut lhs = if p.current().is_some_and(is_sign) {
        let m = p.start();
        p.bump();
        term(p);
        m.complete(p, SyntaxKind::PrefixExpr)
    } else {
        term(p)?
    };
    while p.current().is_some_and(is_adding) {
        let m = lhs.precede(p);
        p.bump();
        if p.current().is_some_and(is_sign) {
            misplaced_sign(p, term);
        } else {
            term(p);
        }
        lhs = m.complete(p, SyntaxKind::BinaryExpr);
    }
    Some(lhs)
}

/// A sign after an operator: report and parse it as a prefix of `operand`.
fn misplaced_sign(p: &mut Parser<'_>, operand: fn(&mut Parser<'_>) -> Option<CompletedMarker>) {
    p.error_token(
        code::PARENTHESES,
        "a sign may only begin a simple expression; parenthesize",
    );
    if !p.enter() {
        return;
    }
    let m = p.start();
    p.bump();
    operand(p);
    m.complete(p, SyntaxKind::PrefixExpr);
    p.leave();
}

fn term(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let mut lhs = factor(p)?;
    while p.current().is_some_and(is_multiplying) {
        let m = lhs.precede(p);
        p.bump();
        factor(p);
        lhs = m.complete(p, SyntaxKind::BinaryExpr);
    }
    Some(lhs)
}

/// `primary [** primary] | abs primary | not primary | logical_operator primary`
fn factor(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let lhs = match p.current() {
        Some(k) if is_factor_prefix(k) => {
            let m = p.start();
            p.bump();
            factor_operand(p);
            m.complete(p, SyntaxKind::PrefixExpr)
        }
        Some(k) if is_sign(k) => {
            p.error_token(
                code::PARENTHESES,
                "a sign may only begin a simple expression; parenthesize",
            );
            if !p.enter() {
                return None;
            }
            let m = p.start();
            p.bump();
            factor(p);
            p.leave();
            m.complete(p, SyntaxKind::PrefixExpr)
        }
        _ => primary(p)?,
    };
    let mut lhs = lhs;
    let mut count = 0;
    while p.at(Kind::Power) {
        if count == 1 {
            p.error_token(
                code::PARENTHESES,
                "exponentiation is not associative; parenthesize",
            );
        } else if count == 0 && lhs.kind() == SyntaxKind::PrefixExpr {
            p.error_token(
                code::PARENTHESES,
                "the operand of '**' must be a primary; parenthesize",
            );
        }
        count += 1;
        let m = lhs.precede(p);
        p.bump();
        factor_operand(p);
        lhs = m.complete(p, SyntaxKind::BinaryExpr);
    }
    Some(lhs)
}

/// The primary operand of a unary operator or `**`. Another operator here
/// needs parentheses; it is reported and parsed as a nested factor.
fn factor_operand(p: &mut Parser<'_>) {
    match p.current() {
        Some(k) if is_factor_prefix(k) || is_sign(k) => {
            p.error_token(
                code::PARENTHESES,
                "an operator operand must be a primary; parenthesize",
            );
            if p.enter() {
                let m = p.start();
                p.bump();
                factor_operand(p);
                m.complete(p, SyntaxKind::PrefixExpr);
                p.leave();
            }
        }
        _ => {
            primary(p);
        }
    }
}

/// Literal, name, aggregate, parenthesized expression, qualified expression or allocator.
fn primary(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    match p.current() {
        Some(Kind::DecimalLiteral | Kind::BasedLiteral) => {
            let m = p.start();
            p.bump();
            if matches!(
                p.current(),
                Some(Kind::Identifier | Kind::ExtendedIdentifier)
            ) {
                let n = p.start();
                p.bump();
                n.complete(p, SyntaxKind::SimpleName);
                Some(m.complete(p, SyntaxKind::PhysicalLiteral))
            } else {
                Some(m.complete(p, SyntaxKind::Literal))
            }
        }
        Some(Kind::StringLiteral) if p.nth_at(1, Kind::LeftParen) => name(p),
        Some(
            Kind::CharacterLiteral | Kind::StringLiteral | Kind::BitStringLiteral | Kind::Null,
        ) => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, SyntaxKind::Literal))
        }
        Some(Kind::Identifier | Kind::ExtendedIdentifier | Kind::DoubleLess) => name(p),
        Some(Kind::LeftParen) => aggregate_or_paren(p),
        Some(Kind::New) => Some(allocator(p)),
        _ => {
            p.missing("expected an expression");
            None
        }
    }
}

/// `( expression )` or an aggregate `( [choices =>] expression {, ...} )`.
pub(super) fn aggregate_or_paren(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if !p.enter() {
        return None;
    }
    let m = p.start();
    p.bump();
    let mut count = 0;
    let mut paren = false;
    loop {
        let e = p.start();
        let start = p.current_range().start;
        let choices = if p.at(Kind::Others) {
            let c = p.start();
            p.bump();
            Some(c)
        } else {
            match discrete_range(p) {
                Some(first) if p.at_any(&[Kind::Bar, Kind::Arrow]) => Some(first.precede(p)),
                Some(first)
                    if matches!(
                        first.kind(),
                        SyntaxKind::RangeExpr | SyntaxKind::SubtypeIndication
                    ) =>
                {
                    let end = p.previous_end();
                    p.report(code::SYNTAX, "a range is not an expression", start..end);
                    None
                }
                _ => None,
            }
        };
        if let Some(c) = choices {
            while p.eat(Kind::Bar) {
                choice(p);
            }
            c.complete(p, SyntaxKind::Choices);
            p.expect(Kind::Arrow, "expected '=>'");
            expression(p);
            e.complete(p, SyntaxKind::ElementAssociation);
        } else if count == 0 && !p.at(Kind::Comma) {
            e.abandon(p);
            paren = true;
        } else {
            e.complete(p, SyntaxKind::ElementAssociation);
        }
        count += 1;
        if !p.eat(Kind::Comma) {
            break;
        }
    }
    p.leave();
    p.expect(Kind::RightParen, "expected ')'");
    let kind = if paren && count == 1 {
        SyntaxKind::ParenExpr
    } else {
        SyntaxKind::Aggregate
    };
    Some(m.complete(p, kind))
}

fn choice(p: &mut Parser<'_>) {
    if !p.eat(Kind::Others) {
        discrete_range(p);
    }
}

/// An expression, `left to|downto right`, or `type_mark range r`.
pub(super) fn discrete_range(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let lhs = expression(p)?;
    if p.at_any(&[Kind::To, Kind::Downto]) {
        let m = lhs.precede(p);
        p.bump();
        simple_expression(p);
        return Some(m.complete(p, SyntaxKind::RangeExpr));
    }
    if p.at(Kind::Range)
        && matches!(
            lhs.kind(),
            SyntaxKind::SimpleName | SyntaxKind::SelectedName | SyntaxKind::AttributeName
        )
    {
        let m = lhs.precede(p);
        let c = p.start();
        p.bump();
        range(p);
        c.complete(p, SyntaxKind::RangeConstraint);
        return Some(m.complete(p, SyntaxKind::SubtypeIndication));
    }
    Some(lhs)
}

/// `left to|downto right`, or a range attribute name.
pub(super) fn range(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let lhs = simple_expression(p)?;
    if p.at_any(&[Kind::To, Kind::Downto]) {
        let m = lhs.precede(p);
        p.bump();
        simple_expression(p);
        return Some(m.complete(p, SyntaxKind::RangeExpr));
    }
    if lhs.kind() != SyntaxKind::AttributeName && !attribute_application(p, lhs) {
        p.error(code::SYNTAX, "expected 'to' or 'downto'");
    }
    Some(lhs)
}

/// The expression just parsed is an attribute name applied to one
/// parenthesized parameter, such as `a'range(1)`. Whether the attribute
/// denotes a range is left to semantic analysis.
fn attribute_application(p: &Parser<'_>, lhs: CompletedMarker) -> bool {
    if lhs.kind() != SyntaxKind::Application || p.previous() != Some(Kind::RightParen) {
        return false;
    }
    let mut depth = 0usize;
    let mut n = 0;
    while let Some(kind) = p.nth_back(n) {
        match kind {
            Kind::RightParen => depth += 1,
            Kind::LeftParen => {
                depth -= 1;
                if depth == 0 {
                    return p.nth_back(n + 2) == Some(Kind::Tick)
                        && matches!(p.nth_back(n + 1), Some(Kind::Identifier | Kind::Range));
                }
            }
            _ => {}
        }
        n += 1;
    }
    false
}

/// `new subtype_indication` or `new qualified_expression`.
fn allocator(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    p.bump();
    match type_mark(p) {
        Some(mark) if p.at(Kind::Tick) && p.nth_at(1, Kind::LeftParen) => {
            let q = mark.precede(p);
            p.bump();
            aggregate_or_paren(p);
            q.complete(p, SyntaxKind::QualifiedExpr);
        }
        Some(mark) => {
            let s = mark.precede(p);
            constraint(p);
            s.complete(p, SyntaxKind::SubtypeIndication);
        }
        None => p.missing("expected a subtype indication or qualified expression"),
    }
    m.complete(p, SyntaxKind::Allocator)
}

/// `( association_element {, association_element} )`. Interface package
/// generic maps also accept `<>` and `default` as actuals.
pub(super) fn association_list(p: &mut Parser<'_>, interface: bool) {
    if !p.enter() {
        return;
    }
    let m = p.start();
    p.bump();
    if p.at(Kind::RightParen) {
        p.error(code::SYNTAX, "expected an association");
    } else {
        loop {
            association_element(p, interface);
            if !p.eat(Kind::Comma) {
                break;
            }
        }
    }
    p.leave();
    p.expect(Kind::RightParen, "expected ')'");
    m.complete(p, SyntaxKind::AssociationList);
}

fn association_element(p: &mut Parser<'_>, interface: bool) {
    let e = p.start();
    if at_element_resolution(p) {
        subtype_indication(p);
    } else if !actual(p, interface)
        && let Some(formal) = discrete_range(p)
    {
        if p.at(Kind::Arrow) {
            let f = formal.precede(p);
            f.complete(p, SyntaxKind::Formal);
            p.bump();
            if at_element_resolution(p) {
                subtype_indication(p);
            } else if !actual(p, interface)
                && let Some(value) = discrete_range(p)
            {
                resolved_subtype(p, value);
            }
        } else {
            resolved_subtype(p, formal);
        }
    }
    e.complete(p, SyntaxKind::AssociationElement);
}

/// `(resolved) std_ulogic_vector` as a generic type actual: a parenthesized
/// resolution indication directly followed by a type mark. No expression
/// puts a name right after a closing parenthesis.
fn at_element_resolution(p: &Parser<'_>) -> bool {
    if !p.at(Kind::LeftParen) {
        return false;
    }
    let mut depth = 0usize;
    let mut n = 0;
    while let Some(k) = p.nth(n) {
        match k {
            Kind::LeftParen => depth += 1,
            Kind::RightParen => {
                depth -= 1;
                if depth == 0 {
                    return matches!(
                        p.nth(n + 1),
                        Some(Kind::Identifier | Kind::ExtendedIdentifier)
                    );
                }
            }
            Kind::Semicolon => return false,
            _ => {}
        }
        n += 1;
    }
    false
}

/// `resolved std_ulogic` as a generic type actual: a name directly followed
/// by a type mark is a resolution function name.
fn resolved_subtype(p: &mut Parser<'_>, lhs: CompletedMarker) {
    if !matches!(
        lhs.kind(),
        SyntaxKind::SimpleName | SyntaxKind::SelectedName
    ) || !matches!(
        p.current(),
        Some(Kind::Identifier | Kind::ExtendedIdentifier)
    ) {
        return;
    }
    let r = lhs.precede(p);
    let resolution = r.complete(p, SyntaxKind::ResolutionIndication);
    let s = resolution.precede(p);
    type_mark(p);
    constraint(p);
    s.complete(p, SyntaxKind::SubtypeIndication);
}

/// `open`, `inertial expression`, and in interface maps `<>` or `default`.
fn actual(p: &mut Parser<'_>, interface: bool) -> bool {
    if p.eat(Kind::Open) || (interface && (p.eat(Kind::Box) || p.eat(Kind::Default))) {
        return true;
    }
    if p.eat(Kind::Inertial) {
        expression(p);
        return true;
    }
    false
}
