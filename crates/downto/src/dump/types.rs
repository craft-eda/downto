//! The `types` dump: per unit, every typed declaration with its type, the
//! predefined operations of each type and what aliases of types bring.
use crate::base::Name;
use crate::ty::TypesReport;
use std::fmt::Write as _;

/// Print `report`. `filter` keeps units of one library and primary name.
///
/// ```text
/// work.p package p.vhd
///   type work.p.t : enumeration (a, b)
///     implicit "=" [work.p.t, work.p.t return std.standard.boolean]
///   constant work.p.c : work.p.t
/// ```
pub fn types(report: &TypesReport, filter: Option<(&str, &str)>) -> String {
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
