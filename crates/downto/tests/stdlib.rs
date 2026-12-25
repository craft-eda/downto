//! Standard library sources lex and parse without diagnostics and reprint
//! exactly, for the authored STD packages and the vendored IEEE packages.
use downto::{Kind, Source, SourceId, UnitKind, lex, parse};
use downto_stdlib::{IEEE_2008_FILES, content_hash, ieee_2008, ieee_contexts_2008, std_2008};

/// Parses `text` and panics with every diagnostic and its line if any is found.
fn assert_clean(label: &str, text: &str) -> Vec<(UnitKind, String)> {
    let source = Source {
        id: SourceId(0),
        text,
    };
    let lexed = lex(source);
    let joined: String = lexed
        .tokens
        .iter()
        .map(|t| &text[t.span.range.clone()])
        .collect();
    assert_eq!(joined, text, "{label}: tokens do not tile the text");
    assert!(
        lexed.tokens.iter().all(|t| t.kind != Kind::Invalid),
        "{label}: invalid token"
    );
    let parsed = parse(source);
    let report: Vec<String> = parsed
        .diagnostics
        .iter()
        .map(|d| {
            let start = d.span.range.start;
            let line = text[..start].matches('\n').count() + 1;
            let line_text = text.lines().nth(line - 1).unwrap_or("");
            format!("{label}:{line}: {} {}\n  {line_text}", d.code, d.message)
        })
        .collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
    assert!(parsed.missing.is_empty(), "{label}: missing tokens");
    assert_eq!(parsed.tree.text(), text, "{label}: reprint differs");
    parsed
        .units
        .iter()
        .map(|u| (u.kind, u.name.to_ascii_lowercase()))
        .collect()
}

#[test]
fn std_sources_parse_cleanly_and_reprint() {
    let units: Vec<_> = std_2008()
        .iter()
        .map(|s| assert_clean(s.path, s.text))
        .collect();
    let package = |name: &str| (UnitKind::Package, name.to_string());
    let body = |name: &str| (UnitKind::PackageBody, name.to_string());
    assert_eq!(units[0], [package("standard")]);
    assert_eq!(units[1], [package("textio"), body("textio")]);
    assert_eq!(units[2], [package("env"), body("env")]);
}

/// Splits a package declaration into lower-case statements at top-level
/// semicolons, without comments and with whitespace collapsed. A comment is
/// cut only if it starts before the first double quote of its line. The
/// comments this leaves in place hold no semicolon, quote or bracket.
fn statements(text: &str) -> Vec<String> {
    let header = text.split("\npackage body").next().unwrap();
    let mut code = String::new();
    for line in header.lines() {
        let quoted = line.find('"').unwrap_or(line.len());
        let cut = line[..quoted].find("--").unwrap_or(line.len());
        code.push_str(&line[..cut]);
        code.push(' ');
    }
    let (mut out, mut current, mut depth, mut in_string) = (Vec::new(), String::new(), 0, false);
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        // A character literal such as '(' or '"' is copied unchanged.
        if c == '\'' && !in_string && chars.get(i + 1) == Some(&'\'') {
            current.extend(&chars[i - 1..i + 2]);
            i += 2;
            continue;
        }
        match c {
            '"' => in_string = !in_string,
            '(' | '[' if !in_string => depth += 1,
            ')' | ']' if !in_string => depth -= 1,
            ';' if !in_string && depth == 0 => {
                let statement = current.split_whitespace().collect::<Vec<_>>().join(" ");
                // The first declaration follows `package <name> is`.
                out.push(match statement.strip_prefix("package ") {
                    Some(rest) => rest.split_once(" is ").map_or("", |(_, d)| d).to_string(),
                    None => statement,
                });
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(if in_string { c } else { c.to_ascii_lowercase() });
    }
    out
}

/// `(kind, designator, signature)` of a subprogram declaration, with the
/// signature written as in an attribute specification.
fn declared_profile(statement: &str) -> Option<(String, String, String)> {
    let rest = statement
        .strip_prefix("pure ")
        .or_else(|| statement.strip_prefix("impure "))
        .unwrap_or(statement);
    let (kind, rest) = rest.split_once(' ')?;
    if kind != "procedure" && kind != "function" {
        return None;
    }
    let name_end = rest.find([' ', '(']).unwrap_or(rest.len());
    let (name, mut rest) = rest.split_at(name_end);
    rest = rest.trim_start();
    let mut types = Vec::new();
    if let Some(inner) = rest.strip_prefix('(') {
        let close = inner.find(')').unwrap();
        for param in inner[..close].split(';') {
            let (names, subtype) = param.split_once(':').unwrap();
            let mark = subtype
                .split_whitespace()
                .find(|w| !["in", "out", "inout", "buffer", "linkage"].contains(w))
                .unwrap();
            for _ in names.split(',') {
                types.push(mark.to_string());
            }
        }
        rest = inner[close + 1..].trim_start();
    }
    let mut signature = types.join(", ");
    if let Some(mark) = rest.strip_prefix("return ") {
        let sep = if signature.is_empty() { "" } else { " " };
        signature = format!("{signature}{sep}return {}", mark.trim());
    }
    Some((kind.to_string(), name.to_string(), format!("[{signature}]")))
}

#[test]
fn every_std_subprogram_is_marked_foreign() {
    use std::collections::BTreeSet;
    for s in std_2008() {
        let mut declared = BTreeSet::new();
        let mut marked = Vec::new();
        for statement in statements(s.text) {
            if let Some(profile) = declared_profile(&statement) {
                assert!(
                    declared.insert(profile),
                    "{}: duplicate {statement}",
                    s.path
                );
            } else if let Some(spec) = statement.strip_prefix("attribute foreign of ") {
                let (target, value) = spec.split_once(" is ").unwrap();
                let (name, rest) = target.split_once(' ').unwrap();
                let (signature, kind) = rest.split_once(" : ").unwrap();
                let profile = (kind.to_string(), name.to_string(), signature.to_string());
                let expected = format!("\"downto:intrinsic std.{}.{name} {signature}\"", s.name);
                assert_eq!(value, expected, "{}: {statement}", s.path);
                marked.push(profile);
            }
        }
        let unique: BTreeSet<_> = marked.iter().cloned().collect();
        assert_eq!(unique.len(), marked.len(), "{}: duplicate mark", s.path);
        assert!(!declared.is_empty(), "{}", s.path);
        assert_eq!(declared, unique, "{}", s.path);
    }
}

#[test]
fn std_and_ieee_content_hashes_are_distinct() {
    let all: Vec<_> = std_2008()
        .iter()
        .chain(ieee_2008())
        .chain(ieee_contexts_2008())
        .collect();
    let mut hashes: Vec<_> = all.iter().map(|s| content_hash(s.text)).collect();
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), all.len());
}

#[test]
fn vendored_ieee_sources_parse_cleanly_and_reprint() {
    let names: Vec<_> = ieee_2008().iter().map(|s| s.name).collect();
    assert_eq!(names, IEEE_2008_FILES);
    for s in ieee_2008() {
        let units = assert_clean(s.path, s.text);
        let expected = match s.name.strip_suffix("-body") {
            Some(package) => (UnitKind::PackageBody, package.to_string()),
            None if s.name == "fixed_pkg" || s.name == "float_pkg" => {
                (UnitKind::PackageInstance, s.name.to_string())
            }
            None => (UnitKind::Package, s.name.to_string()),
        };
        assert_eq!(units, [expected], "{}", s.path);
    }
}

#[test]
fn ieee_contexts_parse_cleanly_and_reprint() {
    for s in ieee_contexts_2008() {
        let units = assert_clean(s.path, s.text);
        assert_eq!(units, [(UnitKind::Context, s.name.to_string())]);
    }
}
