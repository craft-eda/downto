//! Deterministic text printers, one per stage. Output never contains
//! interned ids or addresses and never depends on hash-map order.
use crate::index::{IndexReport, UnitInfo, UnitKind};
use std::fmt::Write as _;

mod bind;
mod design;
mod elab;
mod eval;
mod lowered;
mod types;
pub use bind::{BindCounts, bind};
pub use design::{design, design_json, word, word_json};
pub use elab::{elab, elab_facts};
pub use eval::eval;
pub use lowered::{hir, hir_with_digest};
pub use types::{exprs, types};

fn location(out: &mut String, unit: &UnitInfo) {
    let _ = writeln!(
        out,
        " {}:{}..{}",
        unit.path, unit.range.start, unit.range.end
    );
}

fn deps(out: &mut String, unit: &UnitInfo, indent: &str) {
    let lines: [(&str, Vec<String>); 3] = [
        ("deps", unit.deps.iter().map(ToString::to_string).collect()),
        (
            "binds",
            unit.binds.iter().map(ToString::to_string).collect(),
        ),
        (
            "unresolved",
            unit.unresolved.iter().map(ToString::to_string).collect(),
        ),
    ];
    for (word, items) in lines {
        if items.is_empty() {
            continue;
        }
        out.push_str(indent);
        out.push_str(word);
        for item in items {
            let _ = write!(out, " {item}");
        }
        out.push('\n');
    }
}

/// The `units` dump: the bundled units the listed units reach, each primary
/// unit with its kind, location and direct dependencies, its secondary units
/// indented below it, then the referenced units of external libraries and
/// an analysis order of the listed units.
///
/// `binds` lists architectures named by entity aspects and direct
/// instantiations, `unresolved` those that do not exist; neither orders
/// analysis. The implicit dependency on STD.STANDARD is not printed.
///
/// ```text
/// bundled ieee.std_logic_1164
/// bundled std.standard
/// work.fifo entity fifo.vhd:12..340
///   deps ieee.std_logic_1164 work.fifo_pkg
///   arch rtl fifo.vhd:341..900
///     deps work.fifo work.fifo_pkg
/// ```
pub fn units(report: &IndexReport) -> String {
    let mut out = String::new();
    for id in &report.bundled {
        let _ = writeln!(out, "bundled {id}");
    }
    let mut group = None;
    for unit in &report.units {
        let id = &unit.id;
        let key = (&id.library, &id.primary);
        if id.kind.is_primary() {
            group = Some(key);
            let _ = write!(out, "{}.{} {}", id.library, id.primary, id.kind.word());
            if let Some(target) = &unit.target {
                let _ = write!(out, " of {}.{}", target.library, target.primary);
            }
            location(&mut out, unit);
            deps(&mut out, unit, "  ");
            continue;
        }
        if group != Some(key) {
            group = Some(key);
            let _ = writeln!(out, "{}.{} missing", id.library, id.primary);
        }
        match (id.kind, &id.secondary) {
            (UnitKind::Architecture, Some(arch)) => {
                let _ = write!(out, "  arch {arch}");
            }
            _ => out.push_str("  body"),
        }
        location(&mut out, unit);
        deps(&mut out, unit, "    ");
    }
    for (library, name) in &report.external {
        let _ = writeln!(out, "external {library}.{name}");
    }
    for &i in &report.order {
        let _ = writeln!(out, "order {}", report.units[i].id);
    }
    out
}
