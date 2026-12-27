//! Foundation types shared by every semantic layer: file identities, spans,
//! case-folded names and owned diagnostics. This module imports nothing from
//! the rest of the crate except the root source and span types.
use std::fmt;
use std::sync::Arc;

pub mod strict;

pub use crate::{SourceId, Span};

/// A host-assigned source identity. The syntax layer calls it `SourceId`.
pub type FileId = SourceId;

/// A VHDL designator compared the way the language compares it.
///
/// Basic identifiers fold to lower case, including the ISO 8859-1 letters
/// U+00C0 to U+00DE except U+00D7, consistent with the lexer's letter class.
/// Extended identifiers keep their exact spelling, backslashes included, so
/// `\Foo\` differs from `foo` and from `\foo\`. Names are cheap to clone and
/// order by their folded text, which makes sorted output deterministic.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(Arc<str>);

impl Name {
    /// Fold a designator as written in source.
    pub fn new(spelling: &str) -> Self {
        if spelling.starts_with('\\') {
            return Self(spelling.into());
        }
        Self(spelling.chars().map(fold_char).collect::<String>().into())
    }
    /// A character literal used as a designator, such as `'A'`. Character
    /// literals never fold, so `'A'` differs from `'a'`.
    pub fn character(spelling: &str) -> Self {
        Self(spelling.into())
    }
    /// The folded spelling: lower case for basic identifiers, verbatim otherwise.
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn is_extended(&self) -> bool {
        self.0.starts_with('\\')
    }
}

/// Lower-case one character of a basic identifier.
fn fold_char(c: char) -> char {
    match c {
        'A'..='Z' => c.to_ascii_lowercase(),
        '\u{C0}'..='\u{DE}' if c != '\u{D7}' => char::from_u32(c as u32 + 0x20).unwrap_or(c),
        _ => c,
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", &*self.0)
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Note => "note",
        })
    }
}

/// A diagnostic owned by a query result. Unlike the syntax layer's
/// [`crate::Diagnostic`], the message is an owned string so it can name the
/// units and libraries involved.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub span: Span,
    pub message: String,
    /// Secondary sites with a note each, such as an earlier duplicate.
    pub related: Vec<(Span, String)>,
}

impl Diagnostic {
    pub fn error(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            span,
            message: message.into(),
            related: Vec::new(),
        }
    }
}

impl From<&crate::Diagnostic> for Diagnostic {
    fn from(d: &crate::Diagnostic) -> Self {
        Self::error(d.code, d.span.clone(), d.message)
    }
}

/// A fast hasher for maps that are only looked up, never iterated into
/// output: the multiply-rotate hash rustc uses for its own tables. It is
/// not resistant to inputs crafted to collide (decision 0029).
#[derive(Debug, Default, Clone, Copy)]
pub struct FastHasher(u64);

impl FastHasher {
    const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(Self::SEED);
    }
}

impl std::hash::Hasher for FastHasher {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        if !rest.is_empty() {
            let mut word = [0u8; 8];
            word[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(word));
        }
    }
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }
    fn write_u16(&mut self, i: u16) {
        self.add(u64::from(i));
    }
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    /// The multiplication carries upwards only, so the low bits, which choose
    /// the bucket, hold little of a key such as a name that differs in its
    /// last characters: the high bits take their place.
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}

/// A hash map with [`FastHasher`].
pub type FastMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<FastHasher>>;

/// A hash set with [`FastHasher`].
pub type FastSet<K> = std::collections::HashSet<K, std::hash::BuildHasherDefault<FastHasher>>;
