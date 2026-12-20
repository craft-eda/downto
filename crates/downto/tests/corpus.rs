//! Checks every design of the reference-validated VHDL-2008 corpus.
//!
//! `tests/corpus/manifest.txt` lists each design's sources in analysis order
//! with their logical libraries and the units to elaborate. Each pipeline stage
//! adds its own per-design check here as it becomes able to process the corpus.
use downto::{Source, SourceId, lex};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

struct File {
    library: String,
    path: String,
    text: String,
}

struct Top {
    library: String,
    unit: String,
    generics: Vec<(String, String)>,
}

struct Design {
    name: String,
    files: Vec<File>,
    tops: Vec<Top>,
}

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus")
}

fn designs() -> Vec<Design> {
    let dir = corpus_dir();
    let manifest = std::fs::read_to_string(dir.join("manifest.txt")).unwrap();
    let mut designs: Vec<Design> = Vec::new();
    for (number, line) in manifest.lines().enumerate() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let context = || format!("manifest.txt:{}: {line}", number + 1);
        match fields.as_slice() {
            [] => {}
            [comment, ..] if comment.starts_with('#') => {}
            ["design", name] => designs.push(Design {
                name: name.to_string(),
                files: Vec::new(),
                tops: Vec::new(),
            }),
            ["file", library, path] => {
                let design = designs
                    .last_mut()
                    .unwrap_or_else(|| panic!("{}", context()));
                let text = std::fs::read_to_string(dir.join(path))
                    .unwrap_or_else(|e| panic!("{}: {e}", context()));
                design.files.push(File {
                    library: library.to_string(),
                    path: path.to_string(),
                    text,
                });
            }
            ["top", library, unit, generics @ ..] => {
                let design = designs
                    .last_mut()
                    .unwrap_or_else(|| panic!("{}", context()));
                let generics = generics
                    .iter()
                    .map(|g| {
                        let (name, value) =
                            g.split_once('=').unwrap_or_else(|| panic!("{}", context()));
                        (name.to_string(), value.to_string())
                    })
                    .collect();
                design.tops.push(Top {
                    library: library.to_string(),
                    unit: unit.to_string(),
                    generics,
                });
            }
            _ => panic!("malformed {}", context()),
        }
    }
    designs
}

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
                design.files.iter().any(|f| f.library == top.library),
                "{}: top {}.{} names a library with no sources",
                design.name,
                top.library,
                top.unit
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
