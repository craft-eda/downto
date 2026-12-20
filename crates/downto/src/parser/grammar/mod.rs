//! Recursive descent grammar for VHDL-2008 (IEEE 1076-2008 clauses 3 to 11 and 13).
//!
//! Each function parses one production at the cursor and records it through
//! markers. Functions that cannot find their construct insert a zero-width
//! marker or an error node and leave recovery to the enclosing list.
mod concurrent;
mod configurations;
mod declarations;
mod expressions;
mod interfaces;
mod names;
mod statements;
mod types;
mod units;

use super::core::Parser;
use crate::Kind;
use crate::syntax::SyntaxKind;

pub(crate) use units::source_file;

/// Diagnostic codes of the parse stage.
pub(crate) mod code {
    pub const EXPECTED_UNIT: &str = "DT0100";
    pub const SYNTAX: &str = "DT0101";
    pub const CLOSING_NAME: &str = "DT0102";
    pub const NESTING: &str = "DT0104";
    pub const PARENTHESES: &str = "DT0106";
    pub const REGION: &str = "DT0107";
    pub const UNSUPPORTED: &str = "DT0108";
    pub const STATEMENT_PART: &str = "DT0109";
}

fn is_identifier(kind: Option<Kind>) -> bool {
    matches!(kind, Some(Kind::Identifier | Kind::ExtendedIdentifier))
}

/// A design unit begins at the cursor at file level: `library`, `use`,
/// `context`, a PSL verification unit, or a library unit keyword that does not
/// close a construct.
fn at_unit_start(p: &Parser<'_>) -> bool {
    match p.current() {
        Some(
            Kind::Library | Kind::Use | Kind::Context | Kind::Vunit | Kind::Vmode | Kind::Vprop,
        ) => true,
        Some(Kind::Entity | Kind::Architecture | Kind::Package | Kind::Configuration) => {
            p.previous() != Some(Kind::End) || at_unit_header(p, true)
        }
        _ => false,
    }
}

/// `entity x is`, `architecture x of`, `configuration x of`, `context x is`, and,
/// when `packages` is set, `package [body] x is`.
fn at_unit_header(p: &Parser<'_>, packages: bool) -> bool {
    let (offset, follow) = match p.current() {
        Some(Kind::Entity | Kind::Context) => (1, Kind::Is),
        Some(Kind::Architecture | Kind::Configuration) => (1, Kind::Of),
        Some(Kind::Package) if packages => (if p.nth_at(1, Kind::Body) { 2 } else { 1 }, Kind::Is),
        _ => return false,
    };
    is_identifier(p.nth(offset)) && p.nth_at(offset + 1, follow)
}

/// A token sequence that cannot occur inside any design unit body. Recovery
/// inside units never skips past it.
fn at_hard_boundary(p: &Parser<'_>) -> bool {
    p.at(Kind::Library) || at_unit_header(p, false)
}

/// Defining occurrence of an identifier. A reserved word directly followed by
/// one of `follow` is reported and kept as the intended name.
fn defining_name<'t>(p: &mut Parser<'t>, follow: &[Kind]) -> Option<&'t str> {
    let m = p.start();
    if is_identifier(p.current()) {
        let text = p.nth_text(0);
        p.bump();
        m.complete(p, SyntaxKind::DefiningName);
        return Some(text);
    }
    if p.current().is_some_and(Kind::is_keyword) && p.nth(1).is_some_and(|k| follow.contains(&k)) {
        p.error_token(code::SYNTAX, "a reserved word cannot be an identifier");
        let e = p.start();
        p.bump();
        e.complete(p, SyntaxKind::Error);
        m.complete(p, SyntaxKind::DefiningName);
        return None;
    }
    m.abandon(p);
    p.missing("expected an identifier");
    None
}

/// Subprogram designator: identifier or operator symbol.
fn designator<'t>(p: &mut Parser<'t>, follow: &[Kind]) -> Option<&'t str> {
    if p.at(Kind::StringLiteral) {
        let text = p.nth_text(0);
        let m = p.start();
        p.bump();
        m.complete(p, SyntaxKind::DefiningName);
        return Some(text);
    }
    defining_name(p, follow)
}

/// `identifier {, identifier}` for object, element and interface declarations.
fn identifier_list(p: &mut Parser<'_>) {
    let m = p.start();
    defining_name(p, &[Kind::Colon, Kind::Comma]);
    while p.eat(Kind::Comma) {
        defining_name(p, &[Kind::Colon, Kind::Comma]);
    }
    m.complete(p, SyntaxKind::IdentifierList);
}

/// Text that the closing designator must repeat. Case is ignored for basic
/// identifiers and operator symbols, never for extended identifiers.
fn same_designator(a: &str, b: &str) -> bool {
    if a.starts_with('\\') || b.starts_with('\\') {
        a == b
    } else {
        a.eq_ignore_ascii_case(b)
    }
}

/// Reserved words that may follow `end`.
const CLOSING_WORDS: &[Kind] = &[
    Kind::Entity,
    Kind::Architecture,
    Kind::Package,
    Kind::Body,
    Kind::Configuration,
    Kind::Context,
    Kind::Component,
    Kind::Function,
    Kind::Procedure,
    Kind::Record,
    Kind::Units,
    Kind::Protected,
    Kind::Process,
    Kind::Block,
    Kind::Generate,
    Kind::If,
    Kind::Case,
    Kind::Loop,
    Kind::For,
];

/// `end` followed by a reserved word that closes an enclosing construct, not
/// the current one. The current construct is then unclosed and leaves the
/// `end` to its owner. Words in `own` may close the current construct, or a
/// nested construct of the same kind, and never count as foreign.
fn at_foreign_end(p: &Parser<'_>, own: &[Kind]) -> bool {
    p.at(Kind::End)
        && p.nth(1)
            .is_some_and(|k| CLOSING_WORDS.contains(&k) && !own.contains(&k))
}

/// `end [keywords] [designator] ;` where `keywords` repeat the construct's
/// reserved words (all optional unless `required`). A different closing
/// designator is reported and the construct is kept.
fn end_clause(
    p: &mut Parser<'_>,
    keywords: &[Kind],
    required: bool,
    name: Option<&str>,
    end_message: &'static str,
) {
    p.expect(Kind::End, end_message);
    // A following unit header means the semicolon is missing, not a closing keyword.
    if let Some(&first) = keywords.first()
        && p.at(first)
        && !at_unit_header(p, true)
    {
        for &k in keywords {
            p.expect(k, "expected the closing reserved word");
        }
    } else if p.current().is_some_and(|k| CLOSING_WORDS.contains(&k))
        && (p.nth_at(1, Kind::Semicolon) || is_identifier(p.nth(1)))
        && !at_unit_header(p, true)
    {
        p.error_token(
            code::SYNTAX,
            "closing reserved word does not match the construct",
        );
        let e = p.start();
        p.bump();
        e.complete(p, SyntaxKind::Error);
    } else if required && let Some(&first) = keywords.first() {
        p.expect(first, "expected the closing reserved word");
    }
    if is_identifier(p.current()) || p.at(Kind::StringLiteral) {
        let range = p.current_range();
        let text = p.nth_text(0);
        let m = p.start();
        p.bump();
        m.complete(p, SyntaxKind::ClosingName);
        if let Some(name) = name
            && !same_designator(name, text)
        {
            p.report_always(
                code::CLOSING_NAME,
                "closing name differs from opening name",
                range,
            );
        }
    }
    p.expect(Kind::Semicolon, "expected ';'");
}
