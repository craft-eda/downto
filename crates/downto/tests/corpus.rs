//! Checks every design of the reference-validated VHDL-2008 corpus.
//!
//! Each pipeline stage adds its own per-design check here as it becomes able to
//! process the corpus. The manifest loader lives in `common/corpus.rs`.
mod common;

use common::corpus::{corpus_dir, designs};
use downto::{Source, SourceId, lex, parse};
use std::collections::BTreeSet;
use std::path::Path;

fn vhdl_files(dir: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            vhdl_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            let relative = path.strip_prefix(corpus_dir()).unwrap();
            found.insert(relative.to_str().unwrap().replace('\\', "/"));
        }
    }
}

/// Whether `text` declares an entity or configuration named `unit`, by a
/// whitespace-token scan that ignores case.
fn declares(text: &str, unit: &str) -> bool {
    let words: Vec<String> = text
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    let unit = unit.to_ascii_lowercase();
    words.windows(3).any(|w| {
        w[1] == unit
            && ((w[0] == "entity" && w[2] == "is") || (w[0] == "configuration" && w[2] == "of"))
    })
}

#[test]
fn manifest_is_complete_and_consistent() {
    let designs = designs();
    assert!(designs.len() >= 40, "only {} designs", designs.len());
    let mut names = BTreeSet::new();
    let mut listed = BTreeSet::new();
    for design in &designs {
        assert!(
            names.insert(design.name.as_str()),
            "duplicate design {}",
            design.name
        );
        assert!(!design.files.is_empty(), "{} has no files", design.name);
        assert!(!design.tops.is_empty(), "{} has no top", design.name);
        assert!(
            !design.tools.is_empty(),
            "{} has no reference tool",
            design.name
        );
        for file in &design.files {
            assert!(
                file.path.starts_with(&format!("{}/", design.name)),
                "{} lies outside its design directory",
                file.path
            );
            assert!(
                listed.insert(file.path.as_str()),
                "{} listed twice",
                file.path
            );
            assert!(
                !file.library.is_empty()
                    && file
                        .library
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "bad library name for {}",
                file.path
            );
        }
        for top in &design.tops {
            assert!(
                design
                    .files_in(&top.library)
                    .any(|f| declares(&f.text, &top.unit)),
                "{}: no entity or configuration {} in library {}",
                design.name,
                top.unit,
                top.library
            );
            assert!(
                top.generics
                    .iter()
                    .all(|(n, v)| !n.is_empty() && !v.is_empty())
            );
        }
    }
    let mut on_disk = BTreeSet::new();
    vhdl_files(&corpus_dir(), &mut on_disk);
    let listed: BTreeSet<String> = listed.into_iter().map(str::to_string).collect();
    assert_eq!(on_disk, listed, "corpus files and manifest differ");
}

#[test]
fn lexer_round_trips_every_file() {
    let mut failures = Vec::new();
    for (index, file) in designs().iter().flat_map(|d| &d.files).enumerate() {
        let id = SourceId(index as u32);
        let lexed = lex(Source {
            id,
            text: &file.text,
        });
        let mut end = 0;
        let mut rebuilt = String::with_capacity(file.text.len());
        for token in &lexed.tokens {
            if token.span.source != id
                || token.span.range.start != end
                || token.span.range.is_empty()
            {
                failures.push(format!(
                    "{}: bad token span {:?}",
                    file.path, token.span.range
                ));
                break;
            }
            end = token.span.range.end;
            rebuilt.push_str(&file.text[token.span.range.clone()]);
        }
        if rebuilt != file.text {
            failures.push(format!(
                "{}: tokens cover {end} of {} bytes",
                file.path,
                file.text.len()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn corpus_parses_cleanly_and_reprints() {
    let mut failures = Vec::new();
    let mut count = 0;
    for file in designs().iter().flat_map(|d| &d.files) {
        count += 1;
        let r = parse(Source {
            id: SourceId(0),
            text: &file.text,
        });
        if r.tree.text() != file.text {
            failures.push(format!("{}: reprint differs", file.path));
        }
        for d in &r.diagnostics {
            failures.push(format!(
                "{}:{:?}: {} {}",
                file.path, d.span.range, d.code, d.message
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{count} corpus files, {} problems:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
