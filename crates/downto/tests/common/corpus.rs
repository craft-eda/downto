//! Loader for the reference-validated VHDL-2008 corpus in `tests/corpus`.
//!
//! `manifest.txt` lists each design's sources in analysis order with their
//! logical libraries, the units to elaborate and, optionally, the reference
//! tools that validate it. Integration tests of every pipeline stage use
//! [`designs`] to run their per-design checks.
#![allow(dead_code)]
use std::path::{Path, PathBuf};

pub const TOOLS: [&str; 2] = ["nvc", "ghdl"];

pub struct File {
    pub library: String,
    pub path: String,
    pub text: String,
}

pub struct Top {
    pub library: String,
    pub unit: String,
    pub generics: Vec<(String, String)>,
}

pub struct Design {
    pub name: String,
    pub files: Vec<File>,
    pub tops: Vec<Top>,
    /// Reference tools that accept the design; all of [`TOOLS`] by default.
    pub tools: Vec<String>,
}

impl Design {
    pub fn files_in<'a>(&'a self, library: &'a str) -> impl Iterator<Item = &'a File> + 'a {
        self.files
            .iter()
            .filter(move |f| f.library.eq_ignore_ascii_case(library))
    }
}

pub fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus")
}

pub fn designs() -> Vec<Design> {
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
                tools: TOOLS.map(str::to_string).to_vec(),
            }),
            ["file", library, path] => {
                let text = std::fs::read_to_string(dir.join(path))
                    .unwrap_or_else(|e| panic!("{}: {e}", context()));
                last(&mut designs, &context()).files.push(File {
                    library: library.to_string(),
                    path: path.to_string(),
                    text,
                });
            }
            ["top", library, unit, generics @ ..] => {
                let generics = generics
                    .iter()
                    .map(|g| {
                        let (name, value) =
                            g.split_once('=').unwrap_or_else(|| panic!("{}", context()));
                        (name.to_string(), value.to_string())
                    })
                    .collect();
                last(&mut designs, &context()).tops.push(Top {
                    library: library.to_string(),
                    unit: unit.to_string(),
                    generics,
                });
            }
            ["tools", tools @ ..] if !tools.is_empty() => {
                for tool in tools {
                    assert!(TOOLS.contains(tool), "unknown tool in {}", context());
                }
                last(&mut designs, &context()).tools =
                    tools.iter().map(|t| t.to_string()).collect();
            }
            _ => panic!("malformed {}", context()),
        }
    }
    designs
}

fn last<'a>(designs: &'a mut [Design], context: &str) -> &'a mut Design {
    designs
        .last_mut()
        .unwrap_or_else(|| panic!("line outside a design: {context}"))
}
