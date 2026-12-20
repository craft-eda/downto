//! Enforces the module layering of the library crate: each module may import
//! only modules in earlier layers or in its own layer. Every `crate::` path
//! in a module's sources counts, in `use` items and inline alike. Root items
//! defined in `lib.rs` belong to `base`; root re-exports belong to the module
//! they come from.
use std::collections::BTreeMap;
use std::path::Path;

/// Layers from the bottom up. The prototype `session` and `binding` modules
/// predate the layering and sit just below the printers and the API.
const LAYERS: &[&[&str]] = &[
    &["base"],
    &["lexer", "syntax", "parser"],
    &["db"],
    &["index"],
    &["hir"],
    &["resolve"],
    &["ty"],
    &["infer"],
    &["ir"],
    &["eval"],
    &["validate"],
    &["elab"],
    &["session", "binding"],
    &["dump"],
    &["api"],
];

fn layer(module: &str) -> Option<usize> {
    LAYERS.iter().position(|l| l.contains(&module))
}

/// Strip line comments, including doc comments, keeping line structure.
fn code(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(i) => &line[..i],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn identifier(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..end]
}

/// The first segment of every path imported through `crate::`.
fn crate_paths(text: &str) -> Vec<String> {
    let code = code(text);
    let mut found = Vec::new();
    for (i, _) in code.match_indices("crate::") {
        let before = code[..i].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == ':') {
            continue;
        }
        let rest = code[i + "crate::".len()..].trim_start();
        if let Some(group) = rest.strip_prefix('{') {
            // Top-level items of a `crate::{a::b, c, d::{e, f}}` group.
            let mut depth = 0;
            let mut start = true;
            for (j, c) in group.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' if depth == 0 => break,
                    '}' => depth -= 1,
                    ',' if depth == 0 => start = true,
                    c if start && (c.is_alphanumeric() || c == '_') => {
                        found.push(identifier(&group[j..]).to_owned());
                        start = false;
                    }
                    _ => {}
                }
            }
        } else {
            found.push(identifier(rest).to_owned());
        }
    }
    found
}

/// Root names: items defined in lib.rs map to `base`, re-exports to their
/// module, and module declarations to themselves.
fn root_items(lib: &str) -> BTreeMap<String, String> {
    let mut items = BTreeMap::new();
    let code = code(lib);
    for statement in code.split(';') {
        let s = statement.trim();
        let s = s.strip_prefix("pub ").unwrap_or(s);
        if let Some(path) = s.strip_prefix("use ") {
            let module = identifier(path).to_owned();
            if let Some(group) = path.split_once('{') {
                for item in group.1.trim_end_matches('}').split(',') {
                    let item = item.trim();
                    let name = item.rsplit(" as ").next().unwrap_or(item);
                    let name = name.rsplit("::").next().unwrap_or(name);
                    if !name.is_empty() {
                        items.insert(identifier(name).to_owned(), module.clone());
                    }
                }
            } else {
                let name = path.rsplit("::").next().unwrap_or(path);
                items.insert(identifier(name).to_owned(), module);
            }
        }
    }
    for line in code.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let words = match words.first() {
            Some(&"pub") => &words[1..],
            _ => &words[..],
        };
        match words {
            ["mod", name, ..] => {
                let name = identifier(name).to_owned();
                items.insert(name.clone(), name);
            }
            [
                "struct" | "enum" | "fn" | "type" | "trait" | "const",
                name,
                ..,
            ] => {
                items.insert(identifier(name).to_owned(), "base".to_owned());
            }
            _ => {}
        }
    }
    items
}

/// Violations of the layer table by the sources of `module`.
fn violations(module: &str, text: &str, roots: &BTreeMap<String, String>) -> Vec<String> {
    let Some(own) = layer(module) else {
        return vec![format!("module {module} is missing from the layer table")];
    };
    let mut out = Vec::new();
    for first in crate_paths(text) {
        let target = if layer(&first).is_some() {
            first.clone()
        } else if let Some(m) = roots.get(&first) {
            m.clone()
        } else {
            out.push(format!("{module}: unknown root item crate::{first}"));
            continue;
        };
        match layer(&target) {
            Some(l) if l <= own => {}
            Some(_) => out.push(format!(
                "{module} imports crate::{first} from the higher layer {target}"
            )),
            None => out.push(format!(
                "{module}: {target} is missing from the layer table"
            )),
        }
    }
    out
}

fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn modules_import_only_lower_layers() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = std::fs::read_to_string(src.join("lib.rs")).unwrap();
    let roots = root_items(&lib);
    let mut problems = Vec::new();
    for (name, module) in &roots {
        if name == module && layer(module).is_none() {
            problems.push(format!("module {module} is missing from the layer table"));
        }
    }
    let mut files = Vec::new();
    sources(&src, &mut files);
    files.sort();
    let mut checked = 0;
    for path in files {
        let relative = path.strip_prefix(&src).unwrap();
        let mut parts = relative.iter().map(|p| p.to_str().unwrap());
        let first = parts.next().unwrap();
        if first == "lib.rs" || first == "bin" {
            continue;
        }
        let module = first.trim_end_matches(".rs");
        let text = std::fs::read_to_string(&path).unwrap();
        problems.extend(violations(module, &text, &roots));
        checked += 1;
    }
    assert!(checked > 20, "only {checked} source files checked");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn layering_check_rejects_upward_and_unknown_imports() {
    let roots = BTreeMap::from([
        ("Span".to_owned(), "base".to_owned()),
        ("parse".to_owned(), "parser".to_owned()),
        ("api".to_owned(), "api".to_owned()),
    ]);
    let fine = "use crate::{Span, parser::x};\nuse crate::base::Name;";
    assert!(violations(&["index"], fine, &roots).is_empty());
    let upward = "use crate::{\n    Span,\n    api::Session,\n};";
    assert_eq!(violations(&["index"], upward, &roots).len(), 1);
    let inline = "fn f() { crate::dump::units(x) }";
    assert_eq!(violations(&["db"], inline, &roots).len(), 1);
    // Comments do not count; unknown modules do.
    assert!(violations(&["db"], "// crate::api::Session", &roots).is_empty());
    assert_eq!(violations(&["newmod"], "", &roots).len(), 1);
    assert_eq!(violations(&["db"], "use crate::Mystery;", &roots).len(), 1);
}

#[test]
fn layering_check_resolves_super_and_crate_aliases() {
    let roots = BTreeMap::from([("api".to_owned(), "api".to_owned())]);
    // `super::` from a top-level module names the crate root.
    let up = "fn s() { let _ = super::api::Session::default; }";
    assert_eq!(violations(&["db"], up, &roots).len(), 1);
    // Two levels up from index::context also reach the root.
    let up2 = "use super::super::api::Session;";
    assert_eq!(violations(&["index", "context"], up2, &roots).len(), 1);
    // One level up from index::context stays inside index.
    assert!(violations(&["index", "context"], "use super::units::Seg;", &roots).is_empty());
    // Aliasing the crate root hides the target and is rejected.
    assert_eq!(
        violations(&["db"], "use crate as k;\nfn f() { k::api::x() }", &roots).len(),
        1
    );
    // Whitespace around `::` does not hide a path.
    assert_eq!(
        violations(&["db"], "use crate :: api :: Session;", &roots).len(),
        1
    );
    assert_eq!(
        violations(&["db"], "use super :: api :: Session;", &roots).len(),
        1
    );
}
