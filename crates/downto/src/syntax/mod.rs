//! Lossless concrete syntax tree.
//!
//! The green layer stores kinds, lengths and token text. The red layer
//! ([`SyntaxNode`], [`SyntaxToken`]) adds parent links and byte offsets on demand.
//! [`ast`] wraps red nodes in typed accessors.
pub mod ast;
mod green;
mod kind;
mod node;

pub use green::{GreenBuilder, GreenElement, GreenNode, GreenToken};
pub use kind::SyntaxKind;
pub use node::{SyntaxElement, SyntaxNode, SyntaxToken, WalkEvent};

use std::fmt::Write as _;

/// Deterministic indented dump: one line per node or significant token, with
/// byte ranges. Trivia is omitted. Missing markers print as `missing`.
pub fn dump(root: &SyntaxNode) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for event in root.preorder() {
        match event {
            WalkEvent::Enter(SyntaxElement::Node(node)) => {
                let r = node.text_range();
                let _ = writeln!(
                    out,
                    "{:indent$}{:?}@{}..{}",
                    "",
                    node.kind(),
                    r.start,
                    r.end,
                    indent = depth * 2
                );
                depth += 1;
            }
            WalkEvent::Enter(SyntaxElement::Token(token)) => {
                if token.kind().is_trivia() {
                    continue;
                }
                let r = token.text_range();
                let _ = write!(
                    out,
                    "{:indent$}{:?}@{}..{} ",
                    "",
                    token.kind(),
                    r.start,
                    r.end,
                    indent = depth * 2
                );
                if token.is_missing() {
                    out.push_str("missing");
                } else {
                    for c in token.text().chars() {
                        if c.is_control() {
                            let _ = write!(out, "{}", c.escape_default());
                        } else {
                            out.push(c);
                        }
                    }
                }
                out.push('\n');
            }
            WalkEvent::Leave(_) => depth -= 1,
        }
    }
    out
}
