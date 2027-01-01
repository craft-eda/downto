//! `cargo xtask word`: how many processes of the corpus the word stage
//! lowers and how many it refuses, by reason (WS-12).
//!
//! The counts of every top are recorded in `xtask/word-expected.txt`. A
//! process counts once for each unit of the design it is in, however many
//! instances share the unit. So does a signal whose resolution is refused.
use crate::util::root;
use downto::SourceId;
use downto::api::{ArchDefault, ElabRequest, Session, WordLimits};
use downto::word::{Assignment, Outcome, Reason, Refused, Source};
use downto_testdata::corpus::{Design, load};
use downto_testdata::pool;
use std::collections::BTreeMap;
use std::fmt::Write as _;

const HEADER: &str = "\
# cargo xtask word: the processes of each corpus top by what the word stage makes of them (WS-12).
# DESIGN N lowered L [REASON COUNT]... [signals REASON COUNT...], where the last part counts signals
# and with further parts: anonymous items A [REASON COUNT]..., the anonymous signals of actuals, and
# instances REASON COUNT..., the instances and blocks refused (WS-11)
# total tops T complete C lowered L [REASON COUNT]..., where a complete top has no refusal
# total signals S several M [REASON COUNT]..., where M have more than one source; the same for the other parts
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
    /// The anonymous signals with items, and those without; then the instances
    /// and blocks that are refused.
    anonymous: usize,
    unassigned: BTreeMap<Reason, usize>,
    unconnected: BTreeMap<Reason, usize>,
}

fn reasons(counts: &BTreeMap<Reason, usize>) -> String {
    let each = counts.iter().map(|(r, n)| format!(" {} {n}", r.word()));
    each.collect()
}

impl Counts {
    fn row(&self) -> String {
        format!("lowered {}{}", self.lowered, reasons(&self.refused))
    }

    /// What a row says of the signals and the instances.
    fn others(&self) -> String {
        let mut out = String::new();
        if !self.unresolved.is_empty() {
            out += &format!(" signals{}", reasons(&self.unresolved));
        }
        if self.anonymous > 0 || !self.unassigned.is_empty() {
            let n = self.anonymous;
            out += &format!(" anonymous items {n}{}", reasons(&self.unassigned));
        }
        if !self.unconnected.is_empty() {
            out += &format!(" instances{}", reasons(&self.unconnected));
        }
        out
    }

    fn is_complete(&self) -> bool {
        let all = [
            &self.refused,
            &self.unresolved,
            &self.unassigned,
            &self.unconnected,
        ];
        all.iter().all(|m| m.is_empty())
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
                        s => s.clone(),
                    };
                    let first = s.sources.first().map(of);
                    s.sources.iter().any(|s| Some(of(s)) != first)
                })
                .count();
            for r in &u.refusals {
                let of = match r.of {
                    Refused::Process(_) => continue,
                    Refused::Signal(_) => &mut counts.unresolved,
                    Refused::Anonymous(_) => &mut counts.unassigned,
                    Refused::Instance(_) | Refused::Block(_) => &mut counts.unconnected,
                };
                *of.entry(r.reason).or_default() += 1;
            }
            let has_items = |o: &Assignment| matches!(o, Assignment::Items(_));
            counts.anonymous += (u.anonymous.iter())
                .filter(|a| has_items(&a.outcome))
                .count();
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
            let _ = writeln!(text, "{} {} {}{}", d.name, n + 1, c.row(), c.others());
            tops += 1;
            complete += usize::from(c.is_complete());
            total.lowered += c.lowered;
            total.signals += c.signals;
            total.several += c.several;
            total.anonymous += c.anonymous;
            for (to, from) in [
                (&mut total.refused, &c.refused),
                (&mut total.unresolved, &c.unresolved),
                (&mut total.unassigned, &c.unassigned),
                (&mut total.unconnected, &c.unconnected),
            ] {
                for (reason, n) in from {
                    *to.entry(*reason).or_default() += n;
                }
            }
        }
    }
    let last = format!(
        "total tops {tops} complete {complete} {}\ntotal signals {} several {}{}\ntotal anonymous items {}{}\n\
         total instances{}\n",
        total.row(),
        total.signals,
        total.several,
        reasons(&total.unresolved),
        total.anonymous,
        reasons(&total.unassigned),
        reasons(&total.unconnected)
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
