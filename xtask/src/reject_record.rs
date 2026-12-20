//! `cargo xtask reject-record MANIFEST LOGS [CASE ...]`: fill the `seeded` and
//! `expect` lines of a reject manifest from tool logs.
//!
//! ```text
//! LOGS=/tmp/logs cargo xtask reject [CASE ...]     # inside the pinned nix shell
//! cargo xtask reject-record MANIFEST /tmp/logs [CASE ...]
//! ```
//!
//! For each case with logs, `seeded` becomes the current text of the defect
//! line and each rejecting tool gets an `expect` line: its first error
//! message as an extended regular expression, with paths removed. Existing
//! lines are replaced. Defect paths are relative to `REJECT_DIR` (default:
//! the repository's corpus). Review every recorded message: it must state the
//! case's defect.
use crate::util::{env, root};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub fn main(args: &[String]) -> i32 {
    let [manifest, logs, only @ ..] = args else {
        eprintln!("usage: cargo xtask reject-record MANIFEST LOGS [CASE ...]");
        return 2;
    };
    let base =
        env("REJECT_DIR").map_or_else(|| root().join("crates/downto/tests/reject"), PathBuf::from);
    let only: BTreeSet<&str> = only.iter().map(String::as_str).collect();
    match record(Path::new(manifest), Path::new(logs), &base, &only) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("reject-record: {e}");
            1
        }
    }
}

/// The first error message of `tool` in `log`.
fn first_message(tool: &str, log: &str) -> Option<String> {
    let nvc = Regex::new(r"^\*\* (?:Error|Fatal|Failure): (.*)$").unwrap();
    let ghdl = [
        Regex::new(r":\d+:\d+:\s*error:\s*(.*)$").unwrap(),
        Regex::new(r":\d+:\d+:\s*(\((?:assert|report) failure\).*)$").unwrap(),
        Regex::new(r"^ghdl:error:\s*(.*)$").unwrap(),
        Regex::new(r"^[^ ]*:error:\s*(.*)$").unwrap(),
    ];
    for line in log.lines() {
        if tool == "nvc" {
            if let Some(m) = nvc.captures(line.trim()) {
                return Some(m[1].to_string());
            }
        } else {
            if line.contains(":warning:") {
                continue;
            }
            for pattern in &ghdl {
                if let Some(m) = pattern.captures(line) {
                    return Some(m[1].to_string());
                }
            }
        }
    }
    None
}

/// `message` as an extended regular expression: paths become `.*`, regex
/// metacharacters are escaped, and at most 100 characters are kept.
fn to_regex(message: &str) -> String {
    let path = Regex::new(r#"/[^\s"']+"#).unwrap();
    let message = path.replace_all(message.trim(), "\0");
    let mut out = String::new();
    for ch in message.chars().take(100) {
        match ch {
            '\0' => out.push_str(".*"),
            '.' | '[' | ']' | '(' | ')' | '{' | '}' | '*' | '+' | '?' | '|' | '^' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out.trim().to_string()
}

fn record(manifest: &Path, logs: &Path, base: &Path, only: &BTreeSet<&str>) -> Result<(), String> {
    let read =
        |path: &Path| std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    let text = read(manifest)?;
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.starts_with("case ") && !block.is_empty() {
            blocks.push(std::mem::take(&mut block));
        }
        block.push(line);
    }
    blocks.push(block);
    let mut out: Vec<String> = Vec::new();
    for block in blocks {
        let name = block
            .first()
            .filter(|l| l.starts_with("case "))
            .and_then(|l| l.split_whitespace().nth(1));
        let Some(name) = name.filter(|n| only.is_empty() || only.contains(n)) else {
            out.extend(block.iter().map(|l| l.to_string()));
            continue;
        };
        let defect: Option<Vec<&str>> = block
            .iter()
            .find(|l| l.starts_with("defect "))
            .map(|l| l.split_whitespace().collect());
        let mut verdicts: BTreeMap<&str, &str> = BTreeMap::new();
        for line in &block {
            let words: Vec<&str> = line.split_whitespace().collect();
            if let [verdict @ ("reject" | "accept"), tool, ..] = words.as_slice() {
                verdicts.insert(tool, verdict);
            }
        }
        let mut kept: Vec<&str> = block
            .iter()
            .copied()
            .filter(|l| !l.starts_with("seeded") && !l.starts_with("expect "))
            .collect();
        while kept.last() == Some(&"") {
            kept.pop();
        }
        for line in kept {
            out.push(line.to_string());
            if let Some(defect) = defect.as_ref().filter(|_| line.starts_with("defect ")) {
                let (Some(path), Some(number)) = (defect.get(1), defect.get(2)) else {
                    return Err(format!("{name}: malformed defect line"));
                };
                let number: usize = number
                    .parse()
                    .map_err(|_| format!("{name}: bad defect line {number}"))?;
                let source = read(&base.join(path))?;
                let text = source
                    .lines()
                    .nth(number.saturating_sub(1))
                    .ok_or_else(|| format!("{name}: {path} has no line {number}"))?;
                out.push(format!("seeded {text}"));
            }
        }
        for tool in downto_testdata::TOOLS {
            if verdicts.get(tool) != Some(&"reject") {
                continue;
            }
            let path = logs.join(format!("{name}.{tool}.log"));
            let message = std::fs::read(&path)
                .ok()
                .and_then(|log| first_message(tool, &String::from_utf8_lossy(&log)));
            match message {
                Some(message) => out.push(format!("expect {tool} {}", to_regex(&message))),
                None => eprintln!("{name}: no {tool} message recorded"),
            }
        }
        out.push(String::new());
    }
    let text = out.join("\n");
    std::fs::write(manifest, format!("{}\n", text.trim_end_matches('\n')))
        .map_err(|e| format!("{}: {e}", manifest.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_messages() {
        let nvc = "** Note: x\n** Error: no visible declaration for FOO\n";
        assert_eq!(
            first_message("nvc", nvc).as_deref(),
            Some("no visible declaration for FOO")
        );
        let ghdl = "a.vhd:3:1:warning: w\n/x/a.vhd:4:2:error: no declaration for \"foo\"\n";
        assert_eq!(
            first_message("ghdl", ghdl).as_deref(),
            Some("no declaration for \"foo\"")
        );
        assert_eq!(first_message("ghdl", "fine\n"), None);
    }

    #[test]
    fn messages_become_escaped_patterns() {
        assert_eq!(
            to_regex(" unit /tmp/x/work.E (1 of 2) is bad? "),
            r"unit .* \(1 of 2\) is bad\?"
        );
    }

    #[test]
    fn records_seeded_and_expect_lines() {
        let tmp = crate::util::TempDir::new().unwrap();
        let dir = tmp.path();
        std::fs::write(dir.join("a.vhd"), "entity a is\n  bad;\nend;\n").unwrap();
        std::fs::write(
            dir.join("m.txt"),
            "# header\n\ncase c\ndefect a.vhd 2\nseeded old\nreject nvc analyse\n\
             reject ghdl analyse\nexpect nvc old\n\n\ncase d\nnote untouched\n",
        )
        .unwrap();
        std::fs::write(dir.join("c.nvc.log"), "** Error: bad thing [x]\n").unwrap();
        record(&dir.join("m.txt"), dir, dir, &BTreeSet::from(["c"])).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("m.txt")).unwrap(),
            "# header\n\ncase c\ndefect a.vhd 2\nseeded   bad;\nreject nvc analyse\n\
             reject ghdl analyse\nexpect nvc bad thing \\[x\\]\n\ncase d\nnote untouched\n"
        );
    }
}
