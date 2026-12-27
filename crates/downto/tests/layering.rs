//! Enforces the module layering of the library crate: each module may import
//! only modules in earlier layers or in its own layer. Every path reaching
//! the crate root in a module's sources counts, through `crate::` or
//! `super::`, in `use` items and inline alike; aliasing the crate root is
//! rejected. Workspace crates sit in a layer too: `downto_stdlib` belongs to
//! `api`, in any spelling. Root items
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
    &["nav"],
    &["design"],
    &["word"],
    &["session", "binding"],
    &["dump"],
    &["api"],
    &["serve"],
];

/// Workspace crates and the lowest module that may name them; they sit in
/// that module's layer.
const CRATES: &[(&str, &str)] = &[("downto_stdlib", "api")];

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

/// Remove whitespace around `::`, so `crate :: api` reads as `crate::api`.
fn join_paths(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(i) = rest.find("::") {
        out.push_str(rest[..i].trim_end());
        out.push_str("::");
        rest = rest[i + 2..].trim_start();
    }
    out.push_str(rest);
    out
}

fn ends_word(before: Option<char>) -> bool {
    !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == ':')
}

/// The first segments named by a path continuing at the crate root: one for
/// `a::b`, one per top-level item of `{a::b, c, d::{e, f}}`.
fn first_segments(rest: &str, found: &mut Vec<String>) {
    if let Some(group) = rest.strip_prefix('{') {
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

/// The first segment of every path that reaches the crate root from the
/// module at `module_path`: through `crate::`, or through enough `super::`
/// segments. An alias of the crate root (`use crate as k`) yields `crate`,
/// which belongs to no layer.
fn crate_paths(module_path: &[&str], text: &str) -> Vec<String> {
    let code = join_paths(&code(text));
    let mut found = Vec::new();
    for (i, _) in code.match_indices("crate") {
        let after = &code[i + "crate".len()..];
        if !ends_word(code[..i].chars().next_back())
            || after.starts_with(|c: char| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        if let Some(rest) = after.strip_prefix("::") {
            first_segments(rest, &mut found);
        } else if after.trim_start().starts_with("as ") {
            found.push("crate".to_owned());
        }
    }
    for (i, _) in code.match_indices("super::") {
        if !ends_word(code[..i].chars().next_back()) {
            continue;
        }
        let mut rest = &code[i..];
        let mut up = 0;
        while let Some(r) = rest.strip_prefix("super::") {
            rest = r;
            up += 1;
        }
        if up >= module_path.len() {
            first_segments(rest, &mut found);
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

/// Violations of the layer table by the sources of the module at
/// `module_path`, whose first segment is its top-level module.
fn violations(module_path: &[&str], text: &str, roots: &BTreeMap<String, String>) -> Vec<String> {
    let module = module_path[0];
    let Some(own) = layer(module) else {
        return vec![format!("module {module} is missing from the layer table")];
    };
    let mut out = Vec::new();
    let code = code(text);
    for (name, home) in CRATES {
        let named = code.match_indices(name).any(|(i, _)| {
            let before = code[..i].chars().next_back();
            let after = code[i + name.len()..].chars().next();
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            !word(before) && !word(after)
        });
        if named && layer(home).is_some_and(|l| l > own) {
            out.push(format!(
                "{module} names the crate {name}, which only {home} may use"
            ));
        }
    }
    for first in crate_paths(module_path, text) {
        if first == "crate" {
            out.push(format!("{module} aliases the crate root"));
            continue;
        }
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
        let parts: Vec<&str> = relative.iter().map(|p| p.to_str().unwrap()).collect();
        if parts[0] == "lib.rs" || parts[0] == "bin" {
            continue;
        }
        // `a/b.rs` is module a::b and `a/mod.rs` is module a.
        let module_path: Vec<&str> = parts
            .iter()
            .filter(|p| **p != "mod.rs")
            .map(|p| p.trim_end_matches(".rs"))
            .collect();
        let text = std::fs::read_to_string(&path).unwrap();
        problems.extend(violations(&module_path, &text, &roots));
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
fn layering_check_confines_the_standard_library_crate_to_api() {
    let roots = BTreeMap::new();
    let spellings = [
        "fn _a() { let _ = downto_stdlib::std_2008; }",
        "use downto_stdlib as s;",
        "fn _b() { let _ = ::downto_stdlib::std_2008; }",
        "use downto_stdlib::{ieee_2008, std_2008};",
    ];
    for text in spellings {
        assert_eq!(
            violations(&["index", "context"], text, &roots).len(),
            1,
            "{text}"
        );
        assert_eq!(violations(&["db"], text, &roots).len(), 1, "{text}");
        assert!(violations(&["api"], text, &roots).is_empty(), "{text}");
    }
    // Names that merely contain the crate name do not count.
    assert!(violations(&["db"], "let my_downto_stdlib_x = 1;", &roots).is_empty());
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

/// Extensions of script languages; repository tooling is Rust only.
const SCRIPT_EXTENSIONS: &[&str] = &[
    "py", "pyw", "pyi", "pyz", "sh", "bash", "zsh", "ksh", "csh", "tcsh", "fish", "ps1", "bat",
    "cmd", "pl", "rb",
];

/// Why a tracked file at `path` with git `mode` and contents `bytes` is a
/// script, if it is one: a script extension, an interpreter line (`#!/` or
/// `#! /`, after an optional byte order mark) whatever the extension, or the
/// executable mode. Rust's `#![...]` attributes are not interpreter lines.
fn script_reason(path: &str, mode: &str, bytes: &[u8]) -> Option<&'static str> {
    let extension = Path::new(path).extension().and_then(|e| e.to_str());
    if extension.is_some_and(|e| SCRIPT_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str())) {
        return Some("script extension");
    }
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    if let Some(rest) = text.strip_prefix(b"#!") {
        let rest = rest.trim_ascii_start();
        if rest.starts_with(b"/") {
            return Some("#! line");
        }
    }
    if mode == "100755" {
        return Some("executable");
    }
    None
}

#[test]
fn script_guard_flags_every_script_form() {
    let flagged = [
        ("tools/a.sh", "100644", &b"echo"[..]),
        ("a.py", "100644", b""),
        ("docs/gen.pyw", "100644", b"#!/usr/bin/env python3\n"),
        ("docs/run.bash", "100644", b"#!/bin/bash\n"),
        ("x.zsh", "100644", b"print"),
        ("x.ps1", "100644", b"Write-Host"),
        ("notes.txt", "100644", b"#! /bin/sh\n"),
        ("run", "100644", b"#!/bin/sh\n"),
        ("RUN.SH", "100644", b""),
        ("t.cfg", "100644", b"#!\t/bin/sh\n"),
        ("bom.md", "100644", b"\xEF\xBB\xBF#!/bin/sh\n"),
        ("tool", "100755", b"\x7fELF"),
    ];
    for (path, mode, bytes) in flagged {
        assert!(script_reason(path, mode, bytes).is_some(), "{path}");
    }
    let clean = [
        ("src/lib.rs", "100644", &b"#![forbid(unsafe_code)]\n"[..]),
        ("README.md", "100644", b"# Downto\n"),
        ("crates/x/tests/a.vhd", "100644", b"-- #!/bin/sh\n"),
    ];
    for (path, mode, bytes) in clean {
        assert_eq!(script_reason(path, mode, bytes), None, "{path}");
    }
}

/// Repository tooling is Rust, run as `cargo xtask`: no tracked file is a
/// script, by extension, by a `#!` line or by its executable mode.
#[test]
fn repository_tracks_no_python_or_shell_scripts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::process::Command::new("git")
        .args(["ls-files", "-s", "-z"])
        .current_dir(&root)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git ls-files failed");
    let mut scripts = Vec::new();
    for entry in output.stdout.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        // `MODE OBJECT STAGE\tPATH`
        let entry = String::from_utf8_lossy(entry);
        let (meta, path) = entry.split_once('\t').expect("ls-files -s entry");
        let mode = meta.split(' ').next().unwrap_or_default();
        let bytes = std::fs::read(root.join(path)).unwrap_or_default();
        if let Some(reason) = script_reason(path, mode, &bytes) {
            scripts.push(format!("{path} ({reason})"));
        }
    }
    assert!(
        scripts.is_empty(),
        "use a `cargo xtask` command instead of: {}",
        scripts.join(", ")
    );
}

#[test]
fn layering_check_places_types_between_resolution_and_inference() {
    let roots = BTreeMap::new();
    // Typing reads name resolution and the HIR ...
    let down = "use crate::resolve::{DeclKey, Def};\nuse crate::hir::ItemTree;";
    assert!(violations(&["ty", "arena"], down, &roots).is_empty());
    // ... and neither resolution nor the HIR may read types back.
    assert_eq!(
        violations(&["resolve", "walk"], "use crate::ty::Ty;", &roots).len(),
        1
    );
    assert_eq!(
        violations(&["hir"], "fn f() { crate::ty::lang_items(x) }", &roots).len(),
        1
    );
    // Typing may not reach the later stages either.
    assert_eq!(
        violations(&["ty"], "use crate::infer::Infer;", &roots).len(),
        1
    );
    assert_eq!(
        violations(&["ty", "report"], "use crate::dump::types;", &roots).len(),
        1
    );
}

/// Every tracked query of the library is registered with the storage of
/// its database, that of `api.rs` or of the file that builds a database of
/// its own: an unregistered one panics the first time it runs, which only
/// the inputs that reach it would show.
#[test]
fn every_tracked_query_is_registered() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let api = code(&std::fs::read_to_string(src.join("api.rs")).unwrap());
    let mut files = Vec::new();
    sources(&src, &mut files);
    files.sort();
    let mut queries = Vec::new();
    for path in files {
        let text = code(&std::fs::read_to_string(&path).unwrap());
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.trim_start().starts_with("#[salsa::tracked") {
                continue;
            }
            // The function the attribute applies to, after any further
            // attributes and its visibility.
            let name = lines[i + 1..].iter().take(8).find_map(|l| {
                let at = l.find("fn ")?;
                let rest = &l[at + 3..];
                Some(identifier(rest).to_owned())
            });
            match name {
                Some(n) if !n.is_empty() => queries.push((path.clone(), n, text.clone())),
                _ => panic!("no function after a tracked attribute in {}", path.display()),
            }
        }
    }
    assert!(queries.len() > 50, "{} tracked queries found", queries.len());
    let missing: Vec<String> = queries
        .iter()
        .filter(|(_, n, own)| {
            let registry = if own.contains("Storage::builder()") { own } else { &api };
            !registry.contains(&format!("::{n}>()")) && !registry.contains(&format!("<{n}>()"))
        })
        .map(|(p, n, _)| format!("{n} ({})", p.display()))
        .collect();
    assert!(missing.is_empty(), "tracked queries not registered in api.rs: {missing:?}");
}
