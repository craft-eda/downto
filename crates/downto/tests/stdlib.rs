//! Standard library sources lex and parse without diagnostics and reprint
//! exactly. IEEE sources are checked only when the host supplies them.
use downto::{Kind, Source, SourceId, UnitKind, lex, parse};
use downto_stdlib::{IEEE_2008_FILES, content_hash, load_ieee_2008, std_2008};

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

#[test]
fn every_std_subprogram_is_marked_foreign() {
    for s in std_2008() {
        let lower = s.text.to_ascii_lowercase();
        let header = lower.split("\npackage body").next().unwrap();
        let declarations = header
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                !l.starts_with("--")
                    && (l.starts_with("procedure ")
                        || l.starts_with("function ")
                        || l.starts_with("pure function ")
                        || l.starts_with("impure function "))
            })
            .count();
        let marks = header.matches("\"downto:intrinsic std.").count();
        assert_eq!(declarations, marks, "{}", s.path);
        assert!(marks > 0, "{}", s.path);
    }
}

#[test]
fn std_content_hashes_are_distinct() {
    let mut hashes: Vec<_> = std_2008().iter().map(|s| content_hash(s.text)).collect();
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), std_2008().len());
}

#[test]
#[ignore = "IEEE check not run: set DOWNTO_IEEE_DIR (see tools/fetch-ieee.sh) and pass --ignored"]
fn ieee_sources_parse_cleanly_and_reprint() {
    let Some(dir) = std::env::var_os("DOWNTO_IEEE_DIR") else {
        panic!("IEEE check not run: DOWNTO_IEEE_DIR is not set");
    };
    let sources = load_ieee_2008(dir.as_ref()).expect("read DOWNTO_IEEE_DIR");
    let names: Vec<_> = sources.iter().map(|s| s.name).collect();
    assert_eq!(names, IEEE_2008_FILES, "incomplete IEEE directory");
    for s in &sources {
        let bytes = std::fs::read(&s.path).unwrap();
        let encoded: Vec<u8> = s.text.chars().map(|c| c as u8).collect();
        assert_eq!(encoded, bytes, "{}: decoding is not lossless", s.name);
        assert_clean(s.name, &s.text);
    }
    println!("checked {} IEEE files", sources.len());
}
