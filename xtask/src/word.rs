//! `cargo xtask word`: how many processes of the corpus the word stage
//! lowers and how many it refuses, by reason (WS-12).
//!
//! The counts of every top are recorded in `xtask/word-expected.txt`. A
//! process counts once for each unit of the design it is in, however many
//! instances share the unit. So does a signal whose resolution is refused.
use crate::util::root;
use downto::SourceId;
use downto::api::{ArchDefault, ElabRequest, Session, WordLimits};
use downto::word::{Outcome, Reason, Refused, Source};
use downto_testdata::corpus::{Design, load};
use downto_testdata::pool;
use std::collections::BTreeMap;
use std::fmt::Write as _;

const HEADER: &str = "\
# cargo xtask word: the processes of each corpus top by what the word stage makes of them (WS-12).
# DESIGN N lowered L [REASON COUNT]... [signals REASON COUNT...], where the last part counts signals
# total tops T complete C lowered L [REASON COUNT]..., where a complete top has no refusal
# total signals S several M [REASON COUNT]..., where M have more than one source
";

/// The processes lowered and those refused by reason, in the order of the
/// reasons.
#[derive(Default)]
struct Counts {
    lowered: usize,
    refused: BTreeMap<Reason, usize>,
    /// The signals with a source, those with several, and those refused.
    signals: usize,
    several: usize,
    unresolved: BTreeMap<Reason, usize>,
}

fn reasons(counts: &BTreeMap<Reason, usize>) -> String {
    let each = counts.iter().map(|(r, n)| format!(" {} {n}", r.word()));
    each.collect()
}

impl Counts {
    fn row(&self) -> String {
        format!("lowered {}{}", self.lowered, reasons(&self.refused))
    }

    /// What a row says of the signals.
    fn signals(&self) -> String {
        match self.unresolved.is_empty() {
            true => String::new(),
            false => format!(" signals{}", reasons(&self.unresolved)),
        }
    }
}

fn count(design: &Design) -> Result<Vec<Counts>, String> {
    let mut s = Session::default();
    for (i, f) in design.files.iter().enumerate() {
        s.set_file(SourceId(i as u32), &f.path, &f.library, f.text.as_str());
    }
    let tops = design.tops.iter().map(|top| {
        let mut req = ElabRequest::new(&top.library, &top.unit);
        req.generics = top.generics.clone();
        req.arch_default = ArchDefault::LastInFileOrder;
        let report = s.word(&req, WordLimits::default())?;
        let mut counts = Counts::default();
        for u in &report.units {
            counts.signals += u.signals.len();
            // The items of a process for the parts of a signal are one source.
            counts.several += (u.signals.iter())
                .filter(|s| {
                    let of = |s: &Source| match s {
                        Source::Item(i) => Source::Process(u.items[i.index()].process),
                        s => *s,
                    };
                    let first = s.sources.first().map(of);
                    s.sources.iter().any(|s| Some(of(s)) != first)
                })
                .count();
            for r in &u.refusals {
                if let Refused::Signal(_) = r.of {
                    *counts.unresolved.entry(r.reason).or_default() += 1;
                }
            }
            for p in &u.processes {
                match &p.outcome {
                    Outcome::Items(_) => counts.lowered += 1,
                    Outcome::Refused(r) => {
                        let reason = u.refusals[r.index()].reason;
                        *counts.refused.entry(reason).or_default() += 1;
                    }
                }
            }
        }
        Ok(counts)
    });
    tops.collect()
}

pub fn main(args: &[String]) -> i32 {
    let write = match args {
        [] => false,
        [a] if a == "--write" => true,
        _ => {
            eprintln!("usage: cargo xtask word [--write]");
            return 2;
        }
    };
    let dir = root().join("crates/downto/tests/corpus");
    let designs = match load(&dir.join("manifest.txt"), &dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let results = pool::map(&designs, |d| d.name.clone(), || (), |(), d| count(d));
    let mut text = HEADER.to_owned();
    let (mut tops, mut complete, mut total) = (0, 0, Counts::default());
    for (d, result) in designs.iter().zip(results) {
        let list = match result {
            Ok(list) => list,
            Err(e) => {
                eprintln!("word: {}: {e}", d.name);
                return 1;
            }
        };
        for (n, c) in list.iter().enumerate() {
            let _ = writeln!(text, "{} {} {}{}", d.name, n + 1, c.row(), c.signals());
            tops += 1;
            complete += usize::from(c.refused.is_empty() && c.unresolved.is_empty());
            total.lowered += c.lowered;
            for (reason, n) in &c.refused {
                *total.refused.entry(*reason).or_default() += n;
            }
            total.signals += c.signals;
            total.several += c.several;
            for (reason, n) in &c.unresolved {
                *total.unresolved.entry(*reason).or_default() += n;
            }
        }
    }
    let last = format!(
        "total tops {tops} complete {complete} {}\ntotal signals {} several {}{}\n",
        total.row(),
        total.signals,
        total.several,
        reasons(&total.unresolved)
    );
    text += &last;
    print!("{last}");
    let path = root().join("xtask/word-expected.txt");
    if write {
        if let Err(e) = std::fs::write(&path, text) {
            eprintln!("word: {}: {e}", path.display());
            return 2;
        }
        return 0;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    if expected == text {
        return 0;
    }
    let old: Vec<&str> = expected.lines().collect();
    let new: Vec<&str> = text.lines().collect();
    for l in old.iter().filter(|l| !new.contains(l)) {
        println!("-{l}");
    }
    for l in new.iter().filter(|l| !old.contains(l)) {
        println!("+{l}");
    }
    eprintln!("word: the counts differ from xtask/word-expected.txt; --write records them");
    1
}
