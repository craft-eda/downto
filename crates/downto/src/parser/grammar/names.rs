//! Names (LRM 8): simple, operator symbol, selected, attribute, external, and
//! applications. `f(x)` is one Application node whether it denotes a call,
//! an index, a slice or a conversion. Types decide later.
use super::expressions::{aggregate_or_paren, association_list, expression};
use super::types::subtype_indication;
use super::{code, is_identifier};
use crate::Kind;
use crate::parser::core::{CompletedMarker, Parser};
use crate::syntax::SyntaxKind;

/// A name in an expression or reference position, including applications and
/// qualified expressions. Records a missing node when no name starts here.
pub(super) fn name(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let result = name_with(p, true);
    if result.is_none() {
        p.missing("expected a name");
    }
    result
}

/// A type mark or unit reference: simple, selected and attribute names only.
/// Returns None without recording anything when no name starts here.
pub(super) fn type_mark(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    name_with(p, false)
}

fn name_with(p: &mut Parser<'_>, full: bool) -> Option<CompletedMarker> {
    let start = p.current_range().start;
    let mut lhs = match p.current() {
        Some(Kind::Identifier | Kind::ExtendedIdentifier) => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::SimpleName)
        }
        Some(Kind::StringLiteral) => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::OperatorSymbol)
        }
        Some(Kind::DoubleLess) if full => external_name(p)?,
        _ => return None,
    };
    // Where the parentheses of the name that a type attribute follows open.
    let mut links: Vec<usize> = Vec::new();
    loop {
        match p.current() {
            Some(Kind::Dot) => {
                let m = lhs.precede(p);
                p.bump();
                if p.at_any(&[
                    Kind::Identifier,
                    Kind::ExtendedIdentifier,
                    Kind::CharacterLiteral,
                    Kind::StringLiteral,
                    Kind::All,
                ]) {
                    p.bump();
                } else {
                    p.missing_token(Kind::Identifier);
                    p.error(code::SYNTAX, "expected a suffix after '.'");
                }
                lhs = m.complete(p, SyntaxKind::SelectedName);
            }
            Some(Kind::Tick) if p.nth_at(1, Kind::LeftParen) => {
                if !full {
                    break;
                }
                // Whether the prefix denotes a type is left to semantics.
                if !matches!(
                    lhs.kind(),
                    SyntaxKind::SimpleName | SyntaxKind::SelectedName | SyntaxKind::AttributeName
                ) {
                    let end = p.previous_end();
                    p.report(
                        code::SYNTAX,
                        "the prefix of a qualified expression must be a type mark",
                        start..end,
                    );
                }
                let m = lhs.precede(p);
                p.bump();
                aggregate_or_paren(p);
                lhs = m.complete(p, SyntaxKind::QualifiedExpr);
                break;
            }
            Some(Kind::Tick) => {
                let m = lhs.precede(p);
                p.bump();
                attribute_designator(p);
                lhs = m.complete(p, SyntaxKind::AttributeName);
            }
            Some(Kind::LeftBracket) if full && at_signature_attribute(p) => {
                let m = lhs.precede(p);
                signature(p);
                p.expect(Kind::Tick, "expected an attribute after the signature");
                attribute_designator(p);
                lhs = m.complete(p, SyntaxKind::AttributeName);
            }
            Some(Kind::LeftParen) if full || at_type_attribute_chain(p, &mut links) => {
                let m = lhs.precede(p);
                association_list(p, false);
                lhs = m.complete(p, SyntaxKind::Application);
            }
            _ => break,
        }
    }
    Some(lhs)
}

/// In a type mark, `(` belongs to the name only when the name continues to
/// an attribute that denotes a type, as in `rec(0).field'subtype`. Otherwise
/// it starts a constraint. `links` keeps where each `(` up to the attribute
/// opens, so that the tokens of a long name are read ahead once.
fn at_type_attribute_chain(p: &Parser<'_>, links: &mut Vec<usize>) -> bool {
    if links.binary_search(&p.position()).is_ok() {
        return true;
    }
    links.clear();
    let mut n = 0;
    let mut depth = 0usize;
    while let Some(k) = p.nth(n) {
        match k {
            Kind::LeftParen => {
                if depth == 0 {
                    links.push(p.position() + n);
                }
                depth += 1;
            }
            Kind::RightParen if depth == 0 => break,
            Kind::RightParen => depth -= 1,
            Kind::Semicolon => break,
            _ if depth > 0 => {}
            Kind::Dot if is_identifier(p.nth(n + 1)) => n += 1,
            Kind::Tick
                if p.nth_at(n + 1, Kind::Subtype)
                    || (p.nth_at(n + 1, Kind::Identifier)
                        && ["element", "base"]
                            .iter()
                            .any(|a| p.nth_text(n + 1).eq_ignore_ascii_case(a))) =>
            {
                return true;
            }
            _ => break,
        }
        n += 1;
    }
    links.clear();
    false
}

fn attribute_designator(p: &mut Parser<'_>) {
    if is_identifier(p.current()) || p.at_any(&[Kind::Range, Kind::Subtype]) {
        p.bump();
    } else {
        p.missing_token(Kind::Identifier);
        p.error(code::SYNTAX, "expected an attribute designator");
    }
}

/// `[` ... `]` directly followed by a tick.
fn at_signature_attribute(p: &Parser<'_>) -> bool {
    let mut n = 1;
    while let Some(k) = p.nth(n) {
        match k {
            Kind::RightBracket => return p.nth_at(n + 1, Kind::Tick),
            Kind::Semicolon | Kind::LeftBracket => return false,
            _ => n += 1,
        }
    }
    false
}

/// `[ [type_mark {, type_mark}] [return type_mark] ]`
pub(super) fn signature(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    if !p.at_any(&[Kind::RightBracket, Kind::Return]) {
        loop {
            if type_mark(p).is_none() {
                p.missing("expected a type mark");
                break;
            }
            if !p.eat(Kind::Comma) {
                break;
            }
        }
    }
    if p.eat(Kind::Return) && type_mark(p).is_none() {
        p.missing("expected a type mark");
    }
    p.expect(Kind::RightBracket, "expected ']'");
    m.complete(p, SyntaxKind::Signature);
}

/// `<< constant|signal|variable pathname : subtype_indication >>`
fn external_name(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if !p.enter() {
        return None;
    }
    let m = p.start();
    p.bump();
    if p.at_any(&[Kind::Constant, Kind::Signal, Kind::Variable]) {
        p.bump();
    } else {
        p.missing_token(Kind::Signal);
        p.error(code::SYNTAX, "expected 'constant', 'signal' or 'variable'");
    }
    let path = p.start();
    if p.eat(Kind::At) {
        path_identifier(p);
        while p.eat(Kind::Dot) {
            path_identifier(p);
        }
    } else {
        if !p.eat(Kind::Dot) {
            while p.eat(Kind::Caret) {
                p.expect(Kind::Dot, "expected '.' after '^'");
            }
        }
        loop {
            path_identifier(p);
            if p.at(Kind::LeftParen) {
                p.bump();
                expression(p);
                p.expect(Kind::RightParen, "expected ')'");
            }
            if !p.eat(Kind::Dot) {
                break;
            }
        }
    }
    path.complete(p, SyntaxKind::ExternalPathname);
    p.expect(Kind::Colon, "expected ':'");
    subtype_indication(p);
    p.expect(Kind::DoubleGreater, "expected '>>'");
    p.leave();
    Some(m.complete(p, SyntaxKind::ExternalName))
}

fn path_identifier(p: &mut Parser<'_>) {
    if is_identifier(p.current()) {
        p.bump();
    } else {
        p.missing_token(Kind::Identifier);
        p.error(code::SYNTAX, "expected a pathname element");
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::core::steps;
    use crate::{Source, SourceId, parse};

    /// The prefix of a type attribute in a type mark is read ahead once,
    /// however many indexed names and slices it nests (LRM 6.3, 8.6).
    #[test]
    fn a_long_prefix_of_a_type_attribute_is_read_ahead_once() {
        for link in ["(1 to 6)", "(f(1), (2))", ".v(1)"] {
            for attribute in ["subtype", "element", "base"] {
                let text = format!(
                    "entity e is end entity;\narchitecture a of e is\n  \
                     signal k : s{}'{attribute}(1 to 2);\nbegin\nend architecture;\n",
                    link.repeat(20_000)
                );
                // A few dozen reads for each token, and not one for each token
                // and link.
                let (r, _) = steps::measure(64 * text.len(), || {
                    parse(Source {
                        id: SourceId(1),
                        text: &text,
                    })
                });
                assert!(r.diagnostics.is_empty(), "{link} {attribute}");
            }
        }
    }
}
