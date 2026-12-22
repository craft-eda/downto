//! The `elab` dump: the elaborated hierarchy, one instance per line with
//! its generics, ports, signals and constants indented below it, or the
//! same hierarchy as sorted facts.
use crate::elab::ElabReport;

/// Print the hierarchy of `report`.
///
/// ```text
/// top: work.top(rtl)
///   generic n : integer = 4
///   port d : in bit_vector(3 downto 0)
///   signal s : bit_vector(3 downto 0)
///   u0: work.leaf(a)
///     generic w : natural = 4
///   c0: pending psl
///   _p1: assignment
///     sensitivity d
///     drives s
/// ```
pub fn elab(report: &ElabReport) -> String {
    let mut out = String::new();
    for line in &report.lines {
        for _ in 0..line.depth {
            out.push_str("  ");
        }
        out.push_str(&line.text);
        out.push('\n');
    }
    out
}

/// Print the hierarchy of `report` as facts (decision 0030), one per line,
/// sorted, with `pending PATH KIND` for each construct of a later slice.
pub fn elab_facts(report: &ElabReport) -> String {
    let mut out = String::new();
    for f in &report.facts {
        out.push_str(f);
        out.push('\n');
    }
    out
}
