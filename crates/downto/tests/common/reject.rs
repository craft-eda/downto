//! The reject corpus in `tests/reject`.
//!
//! Every case is a small design with one seeded defect that both pinned
//! reference tools reject. A stage gate is one function over [`cases_at`]:
//! run the stage on [`Case::files`], expect a diagnostic on
//! [`Case::defect_range`] and none on the files of [`Case::twin`]. The loader
//! is shared with `cargo xtask reject` and lives in the `downto-testdata`
//! crate.
#![allow(dead_code, unused_imports)]
pub use downto_testdata::reject::{Case, Class, Stage, Twin, Verdict, line_of, line_range};
use std::path::{Path, PathBuf};

pub fn reject_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reject")
}

pub fn classes() -> Vec<Class> {
    downto_testdata::reject::classes(&reject_dir()).unwrap_or_else(|e| panic!("{e}"))
}

fn load(manifest: &str, gated: bool) -> Vec<Case> {
    let dir = reject_dir();
    downto_testdata::reject::load(&dir.join(manifest), &dir, gated)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The gated cases: both reference tools reject each of them.
pub fn cases() -> Vec<Case> {
    load("manifest.txt", true)
}

/// Cases on which the reference tools disagree. They are not gated.
pub fn disputed() -> Vec<Case> {
    load("disputed.txt", false)
}

pub fn cases_at(stage: Stage) -> impl Iterator<Item = Case> {
    cases().into_iter().filter(move |c| c.stage == Some(stage))
}

/// The twin of every gated case that has one, with the case's name, in
/// manifest order.
pub fn twins() -> Vec<(String, Twin)> {
    cases()
        .into_iter()
        .filter_map(|c| c.twin().map(|t| (c.name, t)))
        .collect()
}
