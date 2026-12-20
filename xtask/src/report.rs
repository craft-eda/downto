//! `cargo xtask report`: validate the acceptance index and summarise the
//! executed Rust integration tests as Markdown.
//!
//! Every line of `docs/examples.tsv` maps a requirement of `docs/spec.md` to
//! a test that `cargo test --workspace --locked --tests -- --list` lists. An
//! unknown requirement or test, or an empty index, fails with exit status 1.
use crate::util::root;
use std::collections::BTreeSet;
use std::process::{Command, Stdio};

pub fn main(args: &[String]) -> i32 {
    if !args.is_empty() {
        eprintln!("usage: cargo xtask report");
        return 2;
    }
    match report() {
        Ok(()) => 0,
        Err(message) => {
            eprintln!("{message}");
            1
        }
    }
}

/// Requirement IDs: the `ABC-12` of every `## ABC-12 ` heading.
fn requirements(spec: &str) -> BTreeSet<String> {
    spec.lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("## ")?;
            let (id, _) = rest.split_once(' ')?;
            let (letters, digits) = id.split_once('-')?;
            let valid = !letters.is_empty()
                && letters.bytes().all(|b| b.is_ascii_uppercase())
                && !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit());
            valid.then(|| id.to_string())
        })
        .collect()
}

fn report() -> Result<(), String> {
    let root = root();
    let read =
        |path: &str| std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let requirements = requirements(&read("docs/spec.md")?);
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let output = Command::new(cargo)
        .args(["test", "--workspace", "--locked", "--tests", "--", "--list"])
        .current_dir(&root)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo test --list: {e}"))?;
    if !output.status.success() {
        return Err(format!("cargo test --list failed: {}", output.status));
    }
    let cases = String::from_utf8_lossy(&output.stdout);
    let names: BTreeSet<&str> = cases
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .collect();
    let mut mapped = BTreeSet::new();
    println!("## Indexed examples\n\n| Requirement | Rust test |\n|---|---|");
    for line in read("docs/examples.tsv")?.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [requirement, name] = fields.as_slice() else {
            return Err(format!("Malformed line {line:?}"));
        };
        if !requirements.contains(*requirement) || !names.contains(name) {
            return Err(format!("Unknown requirement or test in {line:?}"));
        }
        mapped.insert(requirement.to_string());
        println!("| {requirement} | `{name}` |");
    }
    if mapped.is_empty() {
        return Err("No examples indexed".into());
    }
    let missing: Vec<&str> = requirements
        .difference(&mapped)
        .map(String::as_str)
        .collect();
    let missing = if missing.is_empty() {
        "none".to_string()
    } else {
        missing.join(", ")
    };
    println!("\nRequirements without indexed examples: {missing}");
    println!("\nAn index entry indicates an example exists. It does not establish conformance.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::requirements;

    #[test]
    fn requirement_headings() {
        let spec = "## LEX-1 Tokens\n## lex-2 no\n## AB-x no\n### PAR-3 no\n## RES-12 Names\n";
        let ids: Vec<_> = requirements(spec).into_iter().collect();
        assert_eq!(ids, ["LEX-1", "RES-12"]);
    }
}
