//! The reference-validated VHDL-2008 corpus in `tests/corpus`.
//!
//! `manifest.txt` lists each design's sources in analysis order with their
//! logical libraries, the units to elaborate and, optionally, the reference
//! tools that validate it. Integration tests of every pipeline stage use
//! [`designs`] to run their per-design checks. The loader is shared with
//! `cargo xtask corpus` and lives in the `downto-testdata` crate.
#![allow(dead_code, unused_imports)]
pub use downto_testdata::corpus::{Design, File, TOOLS, Top};
use std::path::{Path, PathBuf};

pub fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus")
}

pub fn designs() -> Vec<Design> {
    let dir = corpus_dir();
    downto_testdata::corpus::load(&dir.join("manifest.txt"), &dir).unwrap_or_else(|e| panic!("{e}"))
}
