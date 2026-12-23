//! Edits for incrementality tests and the lit fixture list.
#![allow(dead_code)]
use super::mutate::Rng;
use downto::{Kind, Source, SourceId, SyntaxKind as K, SyntaxNode, parse};
use std::path::{Path, PathBuf};

fn tree(text: &str) -> SyntaxNode {
    parse(Source {
        id: SourceId(0),
        text,
    })
    .tree
}

pub fn lit_fixtures(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            lit_fixtures(&path, out);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            out.push(path);
        }
    }
}

/// The parts of a lit fixture with their libraries: `LIB=PART` on its RUN
/// line names a library, otherwise work.
pub fn fixture_parts(text: &str) -> Vec<(String, String, String)> {
    let mut parts: Vec<(String, String, String)> = Vec::new();
    let mut libraries = std::collections::BTreeMap::new();
    for line in text.split_inclusive('\n') {
        if let Some(name) = line.trim_end().strip_prefix("-- FILE: ") {
            parts.push((name.to_owned(), String::new(), String::new()));
        } else if let Some(last) = parts.last_mut() {
            last.2.push_str(line);
        } else if let Some(run) = line.trim_end().strip_prefix("-- RUN: ") {
            for arg in run.split_whitespace() {
                if let Some((lib, part)) = arg.split_once('=')
                    && !lib.starts_with('-')
                {
                    libraries.insert(part.to_owned(), lib.to_ascii_lowercase());
                }
            }
        }
    }
    for part in &mut parts {
        part.1 = libraries
            .get(&part.0)
            .cloned()
            .unwrap_or_else(|| "work".to_owned());
    }
    parts
}

/// Edits that change no declaration: comments and blank space between
/// lines, other values of decimal literals, and `null;` at the start of a
/// statement sequence. Fewer than `count`, possibly none, when the text
/// offers few places to edit.
pub fn body_edits(text: &str, rng: &mut Rng, count: usize) -> Vec<String> {
    let root = tree(text);
    let mut literals = Vec::new();
    let mut sequences = Vec::new();
    for node in root.descendants() {
        match node.kind() {
            K::Literal => {
                if let Some(t) = node.first_significant_token()
                    && t.kind() == Kind::DecimalLiteral
                    && t.text().bytes().all(|b| b.is_ascii_digit())
                {
                    literals.push(t.text_range());
                }
            }
            K::SequentialStatements if !node.ancestors().any(|a| a.kind() == K::Error) => {
                sequences.push(node.text_range().start);
            }
            _ => {}
        }
    }
    let lines: Vec<usize> = text.match_indices('\n').map(|(i, _)| i + 1).collect();
    let mut out = Vec::new();
    // Without a place to edit there is nothing to return; a literal may
    // be redrawn with its own value, so attempts are bounded as well.
    if lines.is_empty() && literals.is_empty() && sequences.is_empty() {
        return out;
    }
    let mut attempts = 0;
    while out.len() < count && attempts < count * 64 {
        attempts += 1;
        let mut edited = text.to_string();
        match rng.below(4) {
            0 if !lines.is_empty() => {
                let at = lines[rng.below(lines.len())];
                edited.insert_str(at, "  -- edited\n");
            }
            1 if !lines.is_empty() => {
                let at = lines[rng.below(lines.len())];
                edited.insert_str(at, "\n   \t\n");
            }
            2 if !literals.is_empty() => {
                let r = literals[rng.below(literals.len())].clone();
                let value = format!("{}", 1 + rng.below(1000));
                edited.replace_range(r, &value);
            }
            3 if !sequences.is_empty() => {
                let at = sequences[rng.below(sequences.len())];
                edited.insert_str(at, "null; ");
            }
            _ => continue,
        }
        if edited != text {
            out.push(edited);
        }
    }
    out
}

/// Steps of edits of one design: the file each step edits and the texts of
/// all files after the step.
pub type Steps = Vec<(usize, Vec<String>)>;

/// `count` steps of random edits of a design for the tests of incremental
/// against fresh sessions: each step picks a file and mutates it, edits a
/// body or restores the original, which repairs earlier mutations. Returns
/// the file each step edits and the texts of all files after the step.
pub fn edit_steps(design: &super::corpus::Design, rng: &mut Rng, count: usize) -> Steps {
    let mut texts: Vec<String> = design.files.iter().map(|f| f.text.clone()).collect();
    (0..count)
        .map(|_| {
            let i = rng.below(texts.len());
            texts[i] = match rng.below(3) {
                0 => super::mutate::mutations(&texts[i], rng, 1).remove(0),
                1 => body_edits(&texts[i], rng, 1)
                    .pop()
                    .unwrap_or_else(|| texts[i].clone()),
                _ => design.files[i].text.clone(),
            };
            (i, texts.clone())
        })
        .collect()
}

/// `count` random permutations of `0..len`, each drawn from the identity.
pub fn permutations(len: usize, rng: &mut Rng, count: usize) -> Vec<Vec<usize>> {
    (0..count)
        .map(|_| {
            let mut order: Vec<usize> = (0..len).collect();
            for k in (1..len).rev() {
                order.swap(k, rng.below(k + 1));
            }
            order
        })
        .collect()
}
