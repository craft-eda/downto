//! Navigation: what each name occurrence of a design unit denotes, the
//! symbols its declarations form, and the words that describe a
//! declaration. The language server answers definition, references,
//! hover and symbol requests from these queries. See
//! docs/decisions/0048-language-server-navigation.md.
//!
//! - [`unit_marks`] lists the occurrences of one design unit and its
//!   bodies: each name use that name resolution records, with the
//!   declarations it denotes as binding resolves it, or as expression
//!   typing chose them where binding leaves the choice to typing; each
//!   operator symbol whose operation typing chose; and each defining name.
//!   Targets are free of byte offsets, so the occurrences of a unit do not
//!   change when another file is edited, unless what its names denote
//!   changes.
//! - [`file_symbols`] lists the declarations of a file as a tree.
//! - [`hover`] describes a target as the `types` and `eval` actions print
//!   it.
mod hover;
mod marks;
mod symbols;

pub use hover::{alias_target, hover, overload_text};
pub use marks::{
    Marks, Occurrence, Target, TypingChoice, file_marks, file_marks_query, target_span,
    typing_choices, unit_marks_query,
};
pub use symbols::{Symbol, SymbolKind, file_symbols, file_symbols_query};
