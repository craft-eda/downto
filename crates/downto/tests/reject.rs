//! Checks the reject corpus: invalid designs that both reference tools reject.
//!
//! Each semantic stage adds a gate here as it lands: run the stage over
//! `cases_at(stage)`, expect a diagnostic on the defect line and none on the
//! twin. The manifest loader lives in `common/reject.rs`.
mod common;

use common::corpus::File;
use common::reject::{Case, Stage, Verdict, cases, classes, disputed, line_range, reject_dir};
use downto::{Source, SourceId, parse};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const MIN_CASES: usize = 300;
const MIN_CLASSES: usize = 40;
const MIN_PER_CLASS: usize = 5;

fn vhdl_files(dir: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            vhdl_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            let relative = path.strip_prefix(reject_dir()).unwrap();
            found.insert(relative.to_str().unwrap().replace('\\', "/"));
        }
    }
}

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

fn check_case(case: &Case, gated: bool, failures: &mut Vec<String>) {
    let name = &case.name;
    let mut fail = |message: String| failures.push(format!("{name}: {message}"));
    if case.class.is_empty() || case.files.is_empty() || case.defect_line == 0 {
        fail("needs a class, files and a defect".into());
        return;
    }
    if !case.files.iter().any(|f| f.path == case.defect_path) {
        fail(format!("defect file {} is not listed", case.defect_path));
        return;
    }
    if line_range(&case.defect_file().text, case.defect_line).is_none() {
        fail(format!("defect line {} is past the end", case.defect_line));
    }
    for (path, line) in &case.sites {
        match case.files.iter().find(|f| &f.path == path) {
            None => fail(format!("site file {path} is not listed")),
            Some(f) if line_range(&f.text, *line).is_none() => {
                fail(format!("site line {line} of {path} is past the end"))
            }
            Some(_) => {}
        }
    }
    let lines = case.defect_file().text.lines().count();
    if !(20..=80).contains(&lines) {
        fail(format!("defect file has {lines} lines, expected 20 to 80"));
    }
    if let Some(top) = &case.top {
        let found = case
            .files
            .iter()
            .filter(|f| f.library.eq_ignore_ascii_case(&top.library))
            .any(|f| declares(&f.text, &top.unit));
        if !found {
            fail(format!("top {}.{} is not declared", top.library, top.unit));
        }
    }
    match &case.seeded {
        None => fail("needs a seeded line".into()),
        Some(seeded) if seeded != case.defect_text() => fail(format!(
            "line {} is {:?}, seeded {seeded:?}",
            case.defect_line,
            case.defect_text()
        )),
        Some(_) => {}
    }
    match &case.fix {
        Some(fix) if fix == case.defect_text() => fail("fix repeats the defect line".into()),
        None if gated && case.notes.is_empty() => {
            fail("needs a fix, or a note explaining why it has none".into())
        }
        _ => {}
    }
    let tools: BTreeSet<&str> = case.verdicts.iter().map(|(t, _)| t.as_str()).collect();
    if tools != BTreeSet::from(["ghdl", "nvc"]) || case.verdicts.len() != 2 {
        fail("needs exactly one verdict per tool".into());
    }
    let rejecting = case.verdicts.iter().filter(|(_, v)| v.rejects()).count();
    if gated && rejecting != 2 {
        fail("a gated case must be rejected by both tools".into());
    }
    if !gated && (rejecting == 2 || case.notes.is_empty()) {
        fail("a disputed case needs differing verdicts and notes".into());
    }
    for (tool, verdict) in &case.verdicts {
        let expects = case.expects.iter().filter(|(t, _)| t == tool).count();
        if verdict.rejects() != (expects == 1) {
            fail(format!(
                "{tool} needs an expect line exactly when it rejects"
            ));
        }
        if *verdict == Verdict::RejectInitialise && tool != "nvc" {
            fail("only nvc has an initialise phase".into());
        }
    }
    if case.top.is_none()
        && case
            .verdicts
            .iter()
            .any(|(_, v)| matches!(v, Verdict::RejectElaborate | Verdict::RejectInitialise))
    {
        fail("rejected at elaboration but has no top".into());
    }
}

#[test]
fn taxonomy_and_manifests_are_consistent() {
    let classes = classes();
    let stages: BTreeMap<&str, Stage> =
        classes.iter().map(|c| (c.name.as_str(), c.stage)).collect();
    assert_eq!(stages.len(), classes.len(), "duplicate class");
    assert!(classes.len() >= MIN_CLASSES, "{} classes", classes.len());

    let gated = cases();
    let disputed = disputed();
    let mut failures = Vec::new();
    let mut names = BTreeSet::new();
    let mut listed = BTreeSet::new();
    let mut per_class: BTreeMap<&str, usize> = stages.keys().map(|c| (*c, 0)).collect();
    for (case, is_gated) in gated
        .iter()
        .map(|c| (c, true))
        .chain(disputed.iter().map(|c| (c, false)))
    {
        if !names.insert(case.name.as_str()) {
            failures.push(format!("duplicate case {}", case.name));
        }
        match stages.get(case.class.as_str()) {
            None => failures.push(format!("{}: unknown class {}", case.name, case.class)),
            Some(stage) if *stage != case.stage => failures.push(format!(
                "{}: stage {} but class {} belongs to {}",
                case.name,
                case.stage.name(),
                case.class,
                stage.name()
            )),
            Some(_) if is_gated => *per_class.get_mut(case.class.as_str()).unwrap() += 1,
            Some(_) => {}
        }
        for file in &case.files {
            if !listed.insert(file.path.clone()) {
                failures.push(format!("{} is listed twice", file.path));
            }
        }
        check_case(case, is_gated, &mut failures);
    }
    // A class may lack gated cases only where the reference tools disagree on
    // every case of it; it still needs MIN_PER_CLASS disputed cases then.
    let mut all_per_class: BTreeMap<&str, usize> = BTreeMap::new();
    for case in gated.iter().chain(&disputed) {
        *all_per_class.entry(case.class.as_str()).or_default() += 1;
    }
    for class in stages.keys() {
        let total = all_per_class.get(class).copied().unwrap_or(0);
        if total < MIN_PER_CLASS {
            failures.push(format!("class {class} has {total} cases"));
        }
    }
    let covered = per_class.values().filter(|n| **n >= MIN_PER_CLASS).count();
    if covered < MIN_CLASSES {
        failures.push(format!(
            "only {covered} classes have {MIN_PER_CLASS} gated cases"
        ));
    }
    if gated.len() < MIN_CASES {
        failures.push(format!("only {} gated cases", gated.len()));
    }
    let mut on_disk = BTreeSet::new();
    vhdl_files(&reject_dir(), &mut on_disk);
    for path in on_disk.symmetric_difference(&listed) {
        failures.push(format!("{path} is on disk or in a manifest but not both"));
    }
    assert!(
        failures.is_empty(),
        "{} problems:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn parse_clean(label: &str, file: &File, failures: &mut Vec<String>) {
    let r = parse(Source {
        id: SourceId(0),
        text: &file.text,
    });
    if r.tree.text() != file.text {
        failures.push(format!("{label} {}: reprint differs", file.path));
    }
    for d in &r.diagnostics {
        failures.push(format!(
            "{label} {}:{:?}: {} {}",
            file.path, d.span.range, d.code, d.message
        ));
    }
}

/// The defects are semantic: every case, twin and disputed case parses
/// without a diagnostic and reprints exactly.
#[test]
fn every_case_parses_cleanly_and_reprints() {
    let mut failures = Vec::new();
    let mut count = 0;
    for case in cases().iter().chain(&disputed()) {
        for file in &case.files {
            count += 1;
            parse_clean(&case.name, file, &mut failures);
        }
        let twin = case.twin();
        for file in twin.iter().flat_map(|t| &t.files) {
            if twin.as_ref().is_some_and(|t| t.fixed_path == file.path) {
                count += 1;
                parse_clean(&format!("{} twin", case.name), file, &mut failures);
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{count} files, {} problems:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `tools/reject.sh --self-test` runs the script against fake tools: a crash,
/// an acceptance and a rejection for the wrong reason must each fail a case.
#[test]
fn reject_script_fails_crashes_and_wrong_reasons() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/reject.sh");
    let output = std::process::Command::new("bash")
        .arg(script)
        .arg("--self-test")
        .output()
        .expect("bash runs");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
