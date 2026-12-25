//! The differential guard of overload resolution: every expression of the
//! corpus and of the bundled STD and IEEE sources that a recorded baseline
//! typed through an overload keeps that fact, or is listed in
//! `tests/fixtures/overload_changes.txt` with the reason for the change. A
//! fact that became deferred is a change like any other. Every design that
//! has an expression typed through an overload must be in the baseline.
//!
//! The baseline `tests/fixtures/overload_baseline.txt` holds one line per
//! such expression: a 40-bit FNV-1a hash of the design, file, byte range and
//! source text, and a 32-bit hash of its fact as `downto exprs` prints it. Running this
//! test with `DOWNTO_OVERLOAD_BASELINE=write` rewrites it from the current
//! engine; that is done only at a reviewed commit, never to make the guard
//! pass.
use downto::SourceId;
use downto::api::{Session, StdLibraries};
use std::collections::BTreeMap;
use std::path::Path;

mod common;
use common::corpus::{designs, files_of};
use common::pool;
use common::session::Reused;

fn fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// One typed expression.
struct Fact {
    design: String,
    /// The design, file and byte range.
    key: String,
    text: String,
    fact: String,
}

fn facts(design: &str, s: &Session, out: &mut Vec<Fact>) {
    let report = s.exprs(false, &[]);
    for unit in &report.units {
        for line in &unit.lines {
            let (range, rest) = line.split_once(' ').unwrap_or_default();
            let (text, fact) = rest.rsplit_once(" : ").unwrap_or_default();
            out.push(Fact {
                design: design.to_owned(),
                key: format!("{design} {} {range}", unit.path),
                text: text.to_owned(),
                fact: fact.to_owned(),
            });
        }
    }
}

fn all_facts() -> Vec<Fact> {
    // The bundled sources (`None`), the largest item, first, then every
    // design, on the workers of the pool; the facts of the designs first.
    let designs = designs();
    let items: Vec<Option<&common::corpus::Design>> =
        [None].into_iter().chain(designs.iter().map(Some)).collect();
    let name = |item: &Option<&common::corpus::Design>| {
        item.map_or("bundled".to_owned(), |d| d.name.clone())
    };
    let facts_of = |r: &mut Reused, item: &Option<&common::corpus::Design>| {
        let mut out = Vec::new();
        let Some(design) = item else {
            // The bundled sources, as host files so that their expressions
            // are listed.
            let mut s = Session::default();
            s.set_std(StdLibraries::None);
            for (i, f) in downto_stdlib::std_2008()
                .iter()
                .chain(downto_stdlib::ieee_2008())
                .chain(downto_stdlib::ieee_contexts_2008())
                .enumerate()
            {
                s.set_file(SourceId(i as u32), f.path, f.library, f.text);
            }
            facts("bundled", &s, &mut out);
            return out;
        };
        facts(&design.name, r.load(&files_of(&design.files)), &mut out);
        out
    };
    let mut facts = pool::map(&items, name, Reused::new, facts_of);
    facts.rotate_left(1);
    facts.into_iter().flatten().collect()
}

fn chosen(fact: &str) -> bool {
    fact.contains(" via ")
}

fn key(f: &Fact) -> u64 {
    fnv(&format!("{} {}", f.key, f.text)) & 0xff_ffff_ffff
}

#[test]
fn chosen_overloads_match_the_baseline() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let baseline_path = dir.join("overload_baseline.txt");
    let facts = all_facts();
    if std::env::var("DOWNTO_OVERLOAD_BASELINE").as_deref() == Ok("write") {
        let mut lines: Vec<String> = facts
            .iter()
            .filter(|f| chosen(&f.fact))
            .map(|f| format!("{:010x} {:08x}", key(f), fnv(&f.fact) & 0xffff_ffff))
            .collect();
        lines.sort();
        lines.dedup();
        std::fs::write(&baseline_path, lines.join("\n") + "\n").unwrap();
        return;
    }
    let baseline: BTreeMap<u64, u64> = std::fs::read_to_string(&baseline_path)
        .unwrap()
        .lines()
        .filter_map(|l| {
            let (k, v) = l.split_once(' ')?;
            Some((
                u64::from_str_radix(k, 16).ok()?,
                u64::from_str_radix(v, 16).ok()?,
            ))
        })
        .collect();
    let listed: Vec<String> = std::fs::read_to_string(dir.join("overload_changes.txt"))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (change, why) = l.split_once(" -- ").unwrap_or((l, ""));
            assert!(!why.trim().is_empty(), "no reason given for: {l}");
            change.trim().to_owned()
        })
        .collect();
    let mut seen = 0usize;
    let mut deferred = 0usize;
    let mut changed = Vec::new();
    let mut used = vec![false; listed.len()];
    // Per design: whether it has an expression typed through an overload,
    // and whether any of its expressions is in the baseline.
    let mut designs: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for f in &facts {
        let d = designs.entry(f.design.as_str()).or_default();
        d.0 |= chosen(&f.fact);
        let Some(&old) = baseline.get(&key(f)) else {
            continue;
        };
        d.1 = true;
        seen += 1;
        if fnv(&f.fact) & 0xffff_ffff == old {
            continue;
        }
        if f.fact.starts_with("deferred") {
            deferred += 1;
        }
        let line = format!("{} {} => {}", f.key, f.text, f.fact);
        match listed.iter().position(|l| *l == line) {
            Some(i) => used[i] = true,
            None => changed.push(line),
        }
    }
    let unused: Vec<&String> = listed
        .iter()
        .zip(&used)
        .filter(|(_, u)| !**u)
        .map(|(l, _)| l)
        .collect();
    let missing: Vec<&str> = designs
        .iter()
        .filter(|(_, (chosen, known))| *chosen && !*known)
        .map(|(d, _)| *d)
        .collect();
    println!(
        "baseline {} expressions of {} designs, {seen} found, {deferred} now deferred, {} listed changes",
        baseline.len(),
        designs.len() - missing.len(),
        listed.len()
    );
    assert!(
        missing.is_empty(),
        "designs not in the baseline: {missing:?}"
    );
    assert!(
        changed.is_empty(),
        "chosen overloads changed:\n{}",
        changed.join("\n")
    );
    assert!(
        unused.is_empty(),
        "listed changes that did not happen: {unused:?}"
    );
    assert_eq!(seen, baseline.len(), "expressions of the baseline are gone");
}
