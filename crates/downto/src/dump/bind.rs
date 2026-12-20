//! The `bind` dump: every name use of each unit in source order with what
//! it denotes.
use crate::base::Name;
use crate::resolve::BindReport;
use std::fmt::Write as _;

/// Print `report`. `filter` keeps units of one library and primary name;
/// `candidates` lists the candidates of overloaded uses below them.
///
/// ```text
/// work.e(rtl) architecture e.vhd
///   120..123 clk -> work.e.clk@port
///   140..143 "+" -> overloaded(3)
///   150..155 width -> deferred(field)
/// ```
pub fn bind(report: &BindReport, filter: Option<(&str, &str)>, candidates: bool) -> String {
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
        for u in &unit.uses {
            let _ = writeln!(
                out,
                "  {}..{} {} -> {}",
                u.range.start, u.range.end, u.name, u.text
            );
            if candidates {
                for c in &u.candidates {
                    let _ = writeln!(out, "    {c}");
                }
            }
        }
    }
    out
}

/// Counts of name uses by category, for summaries and the corpus gate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BindCounts {
    pub uses: usize,
    pub declaration: usize,
    pub overloaded: usize,
    pub deferred: usize,
    pub formal: usize,
    pub label: usize,
    pub predefined_attribute: usize,
    pub unresolved: usize,
}

impl BindCounts {
    pub fn of(report: &BindReport) -> Self {
        use crate::resolve::Category as C;
        let mut n = Self::default();
        for u in report.units.iter().flat_map(|u| &u.uses) {
            n.uses += 1;
            match u.category {
                C::Declaration => n.declaration += 1,
                C::Overloaded => n.overloaded += 1,
                C::Deferred => n.deferred += 1,
                C::Formal => n.formal += 1,
                C::Label => n.label += 1,
                C::PredefinedAttribute => n.predefined_attribute += 1,
                C::Unresolved => n.unresolved += 1,
            }
        }
        n
    }

    pub fn add(&mut self, other: &Self) {
        self.uses += other.uses;
        self.declaration += other.declaration;
        self.overloaded += other.overloaded;
        self.deferred += other.deferred;
        self.formal += other.formal;
        self.label += other.label;
        self.predefined_attribute += other.predefined_attribute;
        self.unresolved += other.unresolved;
    }
}
