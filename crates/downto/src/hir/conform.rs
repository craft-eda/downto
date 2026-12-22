//! Lexical conformance of a completion with its declaration (LRM 4.10):
//! the specification of a subprogram body and of its declaration, and the
//! subtype indication of a full constant declaration and of its deferred
//! declaration, must be the same sequence of lexical elements.
//!
//! The comparison allows what both pinned reference tools allow: case and
//! layout, an expanded name in place of a simple name and numeric literals
//! of equal value written differently. An omitted mode or class is not the
//! same as an explicit one. The reserved word `pure` is kept, so that name
//! resolution can tell a specification that differs only by it, a
//! deviation (`DT0905`), from one that does not conform.
use crate::Kind;
use crate::db::{Db, SourceFile, parse};
use crate::index::{FileAstId, ast_id_map};
use crate::syntax::{SyntaxKind as K, SyntaxNode};
use std::sync::Arc;

/// The normalised lexical elements of the specification of the declaration
/// with AST id `ast`: of a subprogram, its specification; of a constant,
/// its subtype indication. A fact of the HIR kept apart from the item tree,
/// so that a completion in another unit depends on these elements alone and
/// editing them does not change the item tree.
#[salsa::tracked(returns(clone))]
pub fn spec_tokens_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Option<Arc<[String]>> {
    db.note_execution("spec_tokens");
    let tree = &parse(db, file).tree;
    let node = ast_id_map(db, file).ptr(ast)?.to_node(tree)?;
    let part = spec_part(&node)?;
    Some(normalise(&part).into())
}

fn spec_part(node: &SyntaxNode) -> Option<SyntaxNode> {
    match node.kind() {
        K::SubprogramSpecification | K::SubtypeIndication => Some(node.clone()),
        K::SubprogramDeclaration | K::SubprogramBody => node
            .children()
            .find(|n| n.kind() == K::SubprogramSpecification),
        K::ConstantDeclaration => node.children().find(|n| n.kind() == K::SubtypeIndication),
        _ => None,
    }
}

fn normalise(node: &SyntaxNode) -> Vec<String> {
    let tokens: Vec<(Kind, String)> = node
        .significant_tokens()
        .filter(|t| !t.is_missing())
        .map(|t| (t.kind(), t.text().to_owned()))
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let (kind, text) = &tokens[i];
        // A prefix of an expanded name: keep only the final suffix.
        if matches!(kind, Kind::Identifier | Kind::ExtendedIdentifier)
            && tokens.get(i + 1).is_some_and(|(k, _)| *k == Kind::Dot)
            && tokens.get(i + 2).is_some_and(|(k, _)| {
                matches!(
                    k,
                    Kind::Identifier | Kind::ExtendedIdentifier | Kind::StringLiteral
                )
            })
        {
            i += 2;
            continue;
        }
        out.push(match kind {
            Kind::ExtendedIdentifier | Kind::StringLiteral | Kind::CharacterLiteral => text.clone(),
            Kind::DecimalLiteral | Kind::BasedLiteral => number(text),
            _ => text.to_ascii_lowercase(),
        });
        i += 1;
    }
    out
}

/// A numeric literal by value where it is an integer that fits, otherwise
/// its text without underscores.
fn number(text: &str) -> String {
    let plain: String = text
        .chars()
        .filter(|c| *c != '_')
        .collect::<String>()
        .to_ascii_lowercase();
    integer(&plain).map_or(plain, |v| v.to_string())
}

fn integer(text: &str) -> Option<u128> {
    let (mantissa, exponent) = match text.rfind(['#', ':']) {
        Some(end) => {
            let rest = &text[end + 1..];
            (&text[..=end], rest.strip_prefix('e').unwrap_or(rest))
        }
        None => match text.split_once('e') {
            Some((m, e)) => (m, e),
            None => (text, ""),
        },
    };
    let exponent: u32 = match exponent.strip_prefix('+').unwrap_or(exponent) {
        "" => 0,
        e => e.parse().ok()?,
    };
    let (base, digits) = match mantissa.split_once(['#', ':']) {
        Some((b, d)) => (b.parse::<u32>().ok()?, d.trim_end_matches(['#', ':'])),
        None => (10, mantissa),
    };
    if digits.contains('.') {
        return None;
    }
    let value = u128::from_str_radix(digits, base).ok()?;
    value.checked_mul(u128::from(base).checked_pow(exponent)?)
}
