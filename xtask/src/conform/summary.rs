//! The comparison of downto's facts with one tool's, counted per fact kind,
//! and the lines of the summary file.
use crate::tool_facts::downto::under;
use crate::tool_facts::facts::{Facts, Kind, UNBOUND, UNKNOWN};
use std::collections::{BTreeMap, BTreeSet};

/// The fact kinds in summary order.
pub const KINDS: [Kind; 7] = [
    Kind::Scope,
    Kind::Instance,
    Kind::Alternative,
    Kind::Generic,
    Kind::Port,
    Kind::Signal,
    Kind::Bounds,
];

/// The column names of [`Counts`], in order.
pub const COLUMNS: &str = "agree differ downto-only tool-only tool-unknown downto-unknown pending";

/// The facts of one kind, by how downto's and a tool's compare.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Known on both sides and equal.
    pub agree: usize,
    /// Known on both sides and different.
    pub differ: usize,
    /// Given by downto only.
    pub downto_only: usize,
    /// Given by the tool only.
    pub tool_only: usize,
    /// `?` from the tool, or an unbound instance the tool omits: the tool
    /// does not report it.
    pub tool_unknown: usize,
    /// `?` from downto and known to the tool, or an unbound instance downto
    /// omits.
    pub downto_unknown: usize,
    /// A tool fact at or under a construct downto leaves pending.
    pub pending: usize,
}

impl Counts {
    pub fn add(&mut self, o: &Counts) {
        self.agree += o.agree;
        self.differ += o.differ;
        self.downto_only += o.downto_only;
        self.tool_only += o.tool_only;
        self.tool_unknown += o.tool_unknown;
        self.downto_unknown += o.downto_unknown;
        self.pending += o.pending;
    }

    /// The counts in the order of [`COLUMNS`].
    pub fn row(&self) -> String {
        format!(
            "{} {} {} {} {} {} {}",
            self.agree,
            self.differ,
            self.downto_only,
            self.tool_only,
            self.tool_unknown,
            self.downto_unknown,
            self.pending
        )
    }

    pub fn disagree(&self) -> usize {
        self.differ + self.downto_only + self.tool_only
    }
}

/// The comparison of downto's facts `ours` with a tool's `theirs`.
#[derive(Debug, Default)]
pub struct Tally {
    pub kinds: BTreeMap<Kind, Counts>,
    /// One line per disagreement: `! FACT | THEIRS`, `< FACT` (downto
    /// only), `> FACT` (the tool only).
    pub disagreements: Vec<String>,
}

fn line(kind: Kind, path: &str, name: &str, value: &str) -> String {
    let mut out = format!("{} {path}", kind.word());
    for field in [name, value] {
        if !field.is_empty() {
            out.push(' ');
            out.push_str(field);
        }
    }
    out
}

/// Compares `ours` with `theirs`, leaving out the tool's facts at or under
/// the constructs `pending` lists.
pub fn tally(ours: &Facts, theirs: &Facts, pending: &[String]) -> Tally {
    let mut t = Tally::default();
    let mut theirs_kept: BTreeMap<(Kind, &str, &str), &str> = BTreeMap::new();
    for (k, p, n, v) in theirs.iter() {
        if under(pending, p) {
            t.kinds.entry(k).or_default().pending += 1;
        } else {
            theirs_kept.insert((k, p, n), v);
        }
    }
    let ours_map: BTreeMap<(Kind, &str, &str), &str> =
        ours.iter().map(|(k, p, n, v)| ((k, p, n), v)).collect();
    let keys: BTreeSet<_> = ours_map.keys().chain(theirs_kept.keys()).copied().collect();
    for key @ (k, p, n) in keys {
        let c = t.kinds.entry(k).or_default();
        let unbound = |v: &str| k == Kind::Instance && v == UNBOUND;
        match (ours_map.get(&key), theirs_kept.get(&key)) {
            (Some(x), Some(y)) if y.contains(UNKNOWN) => {
                let _ = x;
                c.tool_unknown += 1
            }
            (Some(x), Some(_)) if x.contains(UNKNOWN) => c.downto_unknown += 1,
            (Some(x), Some(y)) if x == y => c.agree += 1,
            (Some(x), Some(y)) => {
                c.differ += 1;
                t.disagreements
                    .push(format!("! {} | {y}", line(k, p, n, x)));
            }
            (Some(x), None) if unbound(x) => c.tool_unknown += 1,
            (None, Some(y)) if unbound(y) => c.downto_unknown += 1,
            (Some(x), None) => {
                c.downto_only += 1;
                t.disagreements.push(format!("< {}", line(k, p, n, x)));
            }
            (None, Some(y)) => {
                c.tool_only += 1;
                t.disagreements.push(format!("> {}", line(k, p, n, y)));
            }
            (None, None) => unreachable!(),
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fact_falls_in_one_column() {
        let mut ours = Facts::default();
        let mut theirs = Facts::default();
        ours.add(Kind::Scope, ":t", "", "");
        theirs.add(Kind::Scope, ":t", "", "");
        ours.add(Kind::Generic, ":t", "n", "3");
        theirs.add(Kind::Generic, ":t", "n", "4");
        ours.add(Kind::Generic, ":t", "m", "1");
        theirs.add(Kind::Generic, ":t", "m", UNKNOWN);
        ours.add(Kind::Generic, ":t", "r", UNKNOWN);
        theirs.add(Kind::Generic, ":t", "r", "2");
        ours.add(Kind::Generic, ":t", "q", UNKNOWN);
        theirs.add(Kind::Generic, ":t", "q", UNKNOWN);
        ours.add(Kind::Scope, ":t:a", "", "");
        theirs.add(Kind::Scope, ":t:b", "", "");
        ours.add(Kind::Instance, ":t:u", "", UNBOUND);
        theirs.add(Kind::Instance, ":t:v", "", UNBOUND);
        theirs.add(Kind::Scope, ":t:g(1)", "", "");
        theirs.add(Kind::Signal, ":t:g(1):x", "s", "");
        let t = tally(&ours, &theirs, &[":t:g".to_string()]);
        let scope = t.kinds[&Kind::Scope];
        assert_eq!(
            (
                scope.agree,
                scope.downto_only,
                scope.tool_only,
                scope.pending
            ),
            (1, 1, 1, 1)
        );
        let generic = t.kinds[&Kind::Generic];
        assert_eq!(generic.row(), "0 1 0 0 2 1 0");
        let instance = t.kinds[&Kind::Instance];
        assert_eq!((instance.tool_unknown, instance.downto_unknown), (1, 1));
        assert_eq!(t.kinds[&Kind::Signal].pending, 1);
        assert_eq!(
            t.disagreements,
            ["< scope :t:a", "> scope :t:b", "! generic :t n 3 | 4"]
        );
        let mut total = Counts::default();
        for c in t.kinds.values() {
            total.add(c);
        }
        assert_eq!(total.disagree(), 3);
    }
}
