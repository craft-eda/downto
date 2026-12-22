//! Loaders for the test data of downto, shared by the integration tests and
//! `cargo xtask`.
//!
//! - [`corpus`]: the reference-validated VHDL-2008 corpus,
//!   `crates/downto/tests/corpus/manifest.txt`.
//! - [`reject`]: the reject corpus, `crates/downto/tests/reject/manifest.txt`
//!   and `disputed.txt`.
//! - [`sha256`]: SHA-256, which pins the vendored IEEE sources.
//! - [`pool`]: a worker pool for tests that run many independent inputs.
//!
//! A loader validates the whole manifest and reports the first malformed
//! line as a [`ManifestError`]; nothing is run before that.
use std::fmt;
use std::path::Path;

pub mod corpus;
pub mod pool;
pub mod reject;
pub mod sha256;

/// The reference tools that validate the corpora, in run order.
pub const TOOLS: [&str; 2] = ["nvc", "ghdl"];

/// A malformed manifest line, or an unreadable manifest (`line` 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    /// The manifest path as given to the loader.
    pub manifest: String,
    /// 1-based line number.
    pub line: usize,
    pub message: String,
    /// The offending line.
    pub text: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}: {}", self.manifest, self.message)
        } else {
            write!(
                f,
                "{}:{}: {}: {}",
                self.manifest, self.line, self.message, self.text
            )
        }
    }
}

impl std::error::Error for ManifestError {}

/// A source file of a design or case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub library: String,
    /// Path relative to the corpus directory, as in the manifest.
    pub path: String,
    pub text: String,
}

/// A unit to elaborate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Top {
    pub library: String,
    pub unit: String,
    /// Top-level generic overrides, `NAME=VALUE` in the manifest.
    pub generics: Vec<(String, String)>,
}

/// Byte range of the 1-based `line` of `text`, without its line terminator.
pub fn line_range(text: &str, line: usize) -> Option<std::ops::Range<usize>> {
    let mut start = 0;
    for (number, content) in text.split_inclusive('\n').enumerate() {
        if number + 1 == line {
            let body = content.trim_end_matches(['\n', '\r']);
            return Some(start..start + body.len());
        }
        start += content.len();
    }
    None
}

/// 1-based line of byte `offset` in `text`.
pub fn line_of(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].matches('\n').count() + 1
}

/// Reads a manifest; an unreadable one is a [`ManifestError`] at line 0.
fn read_manifest(manifest: &Path) -> Result<String, ManifestError> {
    std::fs::read_to_string(manifest).map_err(|e| ManifestError {
        manifest: manifest.display().to_string(),
        line: 0,
        message: e.to_string(),
        text: String::new(),
    })
}

/// Parses `NAME=VALUE` generic overrides. Each needs a name and a value, and
/// no name, compared without regard to case, is given twice.
fn generics(words: &[&str]) -> Result<Vec<(String, String)>, String> {
    let mut result: Vec<(String, String)> = Vec::new();
    for word in words {
        let Some((name, value)) = word.split_once('=') else {
            return Err(format!("malformed generic {word}: expected NAME=VALUE"));
        };
        if name.is_empty() {
            return Err(format!("malformed generic {word}: no name"));
        }
        if value.is_empty() {
            return Err(format!("malformed generic {word}: no value"));
        }
        if value.contains('=') {
            return Err(format!("malformed generic {word}: expected NAME=VALUE"));
        }
        if result.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)) {
            return Err(format!("duplicate generic {name}"));
        }
        result.push((name.to_string(), value.to_string()));
    }
    Ok(result)
}

/// Line-by-line context for error reporting.
struct Lines<'a> {
    manifest: &'a Path,
}

impl Lines<'_> {
    fn error(&self, number: usize, message: impl Into<String>, line: &str) -> ManifestError {
        ManifestError {
            manifest: self.manifest.display().to_string(),
            line: number,
            message: message.into(),
            text: line.to_string(),
        }
    }
}

/// A positive decimal number, as the manifests use for line numbers.
fn positive(word: &str) -> Option<usize> {
    word.parse().ok().filter(|n| *n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A fresh directory for one unit test.
    pub fn scratch() -> std::path::PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "downto-testdata-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn line_range_strips_terminators() {
        let text = "a\r\nbc\nd";
        assert_eq!(line_range(text, 1), Some(0..1));
        assert_eq!(line_range(text, 2), Some(3..5));
        assert_eq!(line_range(text, 3), Some(6..7));
        assert_eq!(line_range(text, 4), None);
        assert_eq!(line_of(text, 4), 2);
    }

    #[test]
    fn errors_name_manifest_line_and_text() {
        let lines = Lines {
            manifest: Path::new("m.txt"),
        };
        let e = lines.error(3, "unknown keyword", "frob x");
        assert_eq!(e.to_string(), "m.txt:3: unknown keyword: frob x");
    }
}
