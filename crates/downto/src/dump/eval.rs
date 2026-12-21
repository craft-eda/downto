//! The `eval` dump: per unit, the value of every constant, the ranges of
//! types and subtypes and the position numbers of physical units.
use crate::base::Name;
use crate::validate::EvalReport;
use std::fmt::Write as _;

/// Print `report`. `filter` keeps units of one library and primary name.
///
/// ```text
/// work.p package p.vhd
///   subtype work.p.small = range 0 to 7
///   constant work.p.c = 5
///   constant work.p.w = "0101" (3 downto 0)
///   constant work.p.g : deferred (generic)
/// ```
pub fn eval(report: &EvalReport, filter: Option<(&str, &str)>) -> String {
    let mut out = String::new();
    for unit in &report.units {
        let id = &unit.id;
        if let Some((library, name)) = filter
            && (id.library != Name::new(library) || id.primary != Name::new(name))
        {
            continue;
        }
        let _ = write!(out, "{}.{}", id.library, id.primary);
        if let Some(arch) = &id.secondary {
            let _ = write!(out, "({arch})");
        }
        let _ = writeln!(out, " {} {}", id.kind.word(), unit.path);
        for line in &unit.lines {
            let _ = writeln!(out, "  {line}");
        }
    }
    out
}
