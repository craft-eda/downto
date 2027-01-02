//! The word stage: what each signal of an elaborated design is assigned from
//! which others, and where a value is stored (WS-1 to WS-15, decision 0067).
//!
//! [`Session::word`](crate::api::Session::word) returns a [`WordReport`],
//! whose data the `model` module describes; [`crate::dump::word`] and
//! [`crate::dump::word_json`] print it. The stage turns the processes of the
//! design into items, each with a defining process of the same behaviour in
//! every simulation cycle, and refuses with a reason each process for which
//! it has none (WS-2, WS-12).
//!
//! It reads the design alone, and of the sources only what a part that the
//! design does not have could hold. This version lowers concurrent signal
//! assignments, and processes with one place to wait with the subprograms that
//! they call: combinational ones, registers and latches, with the variables
//! that they store, and drivers that a guard, `null` or `'Z'` turns off. It
//! lists the sources of each signal and how they resolve, and gives the
//! anonymous signals of actuals that are expressions with their items.
mod activity;
mod expr;
mod external;
mod implicit;
mod lower;
mod model;
mod names;
mod resolution;
mod sources;

pub use model::*;
pub(crate) use names::shown;

use crate::base::{Diagnostic, FastSet, Severity, strict};
use crate::db::{Db, Project};
use crate::design::{Design, DesignReport, DesignUnit, Lowered, SourceSpan};
use crate::elab::ElabRequest;
use activity::Observed;
use external::Externals;
use resolution::Functions;
use sources::{Drivers, Sources};
use std::sync::Arc;

/// The name of the format the dumps begin with.
pub const FORMAT: &str = "downto-word";

/// The version of the format. It grows by the rules of the format of the
/// design (DS-1).
pub const VERSION: u32 = 2;

/// Limits of the stage (WS-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordLimits {
    /// The most steps that the execution of one process takes. A step is a
    /// statement executed, a call with its parameters and local objects, a
    /// value joined, once for each choice where a case statement chooses it, a
    /// part that an assignment or a read takes beyond the first, an expression
    /// followed to a value that a driver keeps, one looked at to compare what
    /// two runs leave, or one rewritten or looked at for a settled value.
    /// How a signal is resolved has the same limit.
    pub max_steps: u64,
}

impl Default for WordLimits {
    fn default() -> Self {
        Self {
            max_steps: 1_048_576,
        }
    }
}

/// Elaborate the hierarchy `req` names and lower its processes. An error is a
/// usage error, as for [`crate::elab::report`].
pub(crate) fn report(
    db: &dyn Db,
    project: Project,
    req: &ElabRequest,
    limits: WordLimits,
) -> Result<WordReport, String> {
    let (report, lowered) = crate::design::report_with(db, project, req)?;
    let DesignReport {
        mut design,
        mut diagnostics,
    } = report;
    let is_error = |d: &(Arc<str>, Diagnostic)| d.1.severity == Severity::Error;
    let failed = diagnostics.iter().any(is_error);
    let (mut units, mut own) = words(db, project, &mut design, &lowered, limits, failed);
    strict::apply(&mut own, project.strict(db));
    if !failed && own.iter().any(is_error) {
        // The diagnostics stay those of the default mode.
        units = words(db, project, &mut design, &lowered, limits, true).0;
    }
    diagnostics.append(&mut own);
    crate::design::sort(&mut diagnostics);
    Ok(WordReport {
        design,
        units,
        diagnostics,
    })
}

/// The words of the units of `design` with their diagnostics, or those of a run
/// that has `failed`.
fn words(
    db: &dyn Db,
    project: Project,
    design: &mut Design,
    lowered: &[Arc<Lowered>],
    limits: WordLimits,
    failed: bool,
) -> (Vec<WordUnit>, Vec<(Arc<str>, Diagnostic)>) {
    let without = match failed {
        true => {
            let why = "the run has an error, and only a design without one has items";
            vec![Some((Reason::Unknown, why)); design.units.len()]
        }
        false => outside(design),
    };
    let mut expansion = implicit::expand(design, lowered, &without);
    let own = expansion.own(design);
    let hidden = Drivers::new(db, project, design);
    let externals = Externals::new(design, lowered);
    let functions = Functions::new(db, project, design, limits.max_steps);
    let observed = match failed {
        true => Observed::default(),
        false => Observed::new(design, Sources::new(db, project, design), &externals),
    };
    let (mut units, types) = units(
        &lower::Of {
            design,
            own: &own,
            externals: &externals,
            observed: &observed,
            hidden: &hidden,
            max_steps: limits.max_steps,
        },
        &functions,
        without,
    );
    for (w, refusals) in units.iter_mut().zip(&mut expansion.refusals) {
        w.refusals.append(refusals);
    }
    let mut diagnostics = warnings(design, &units);
    diagnostics.extend(early_reads(design, &units));
    implicit::restore(design, expansion, &mut units, &types);
    (units, diagnostics)
}

/// Why no statement of a unit has items, if that is so.
type Without = Option<(Reason, &'static str)>;

/// The words of each unit of the design, but for those that are `without`, and
/// how many of its types the processes of the source have.
fn units(
    of: &lower::Of<'_>,
    functions: &Functions<'_>,
    without: Vec<Without>,
) -> (Vec<WordUnit>, Vec<usize>) {
    let incoming = lower::incoming(of, &without);
    let units = without.into_iter().enumerate();
    let (mut units, types): (Vec<WordUnit>, Vec<usize>) = units
        .map(|(i, without)| lower::unit(of, i, &incoming, functions, without))
        .unzip();
    activity::mark_driven(of.design, of.externals, &mut units);
    (units, types)
}

/// Why the statements of each unit are not elaborated, if they are not: its
/// architecture is foreign, or every instance of it is below one that is (LRM
/// 14.5.1).
fn outside(design: &Design) -> Vec<Without> {
    let mut out = vec![
        Some((
            Reason::Foreign,
            "the unit is only below architectures with the attribute FOREIGN, whose statements \
             are not elaborated (LRM 14.5.1)"
        ));
        design.units.len()
    ];
    if let Some(top) = design.top {
        out[top.index()] = None;
    }
    // A unit stands after those it instantiates.
    for (i, d) in design.units.iter().enumerate().rev() {
        if out[i].is_some() {
            continue;
        }
        if activity::is_foreign(&d.unit) {
            out[i] = Some((
                Reason::Foreign,
                "the architecture has the attribute FOREIGN, so its statements are not elaborated \
                 (LRM 14.5.1)",
            ));
            continue;
        }
        for c in &d.children {
            out[c.index()] = None;
        }
    }
    out
}

/// A warning for each refusal, once for those of several units that are the
/// same.
fn warnings(design: &Design, units: &[WordUnit]) -> Vec<(Arc<str>, Diagnostic)> {
    let mut seen: FastSet<(SourceSpan, String)> = FastSet::default();
    let mut out = Vec::new();
    for (d, w) in design.units.iter().zip(units) {
        for r in &w.refusals {
            let at = d.span(r.span);
            let message = format!("{} (in {})", refused(d, r), d.name());
            if !seen.insert((at, message.clone())) {
                continue;
            }
            let span = |s: SourceSpan| crate::Span {
                source: design.files[s.file as usize].id,
                range: s.start..s.end,
            };
            let mut warning = Diagnostic::error(r.reason.code(), span(at), message);
            warning.severity = Severity::Warning;
            if let Some(u) = r.unknown {
                let e = &d.explanations[u.index()];
                let note = format!("{}: {}", e.code, e.message);
                warning.related.push((span(e.span), note));
            }
            out.push((design.files[at.file as usize].path.clone(), warning));
        }
    }
    out
}

/// The place of each variable that a process reads before it assigns it and that
/// an item depends on, once for those of several units that are the same.
fn early_reads(design: &Design, units: &[WordUnit]) -> Vec<(Arc<str>, Diagnostic)> {
    let mut seen: FastSet<(SourceSpan, String)> = FastSet::default();
    let mut out = Vec::new();
    for (d, w) in design.units.iter().zip(units) {
        for e in w.processes.iter().flat_map(|p| &p.early) {
            let at = d.span(e.read);
            let message = format!(
                "variable {} is read before the process assigns it, so it has the value of the run \
                 before; the items have the value of the process after further runs for the same \
                 signals (LRM 6.4.2.4) (in {})",
                shown(&d.unit, Driven::Object(e.variable), &[]),
                d.name()
            );
            if !seen.insert((at, message.clone())) {
                continue;
            }
            let span = |s: SourceSpan| crate::Span {
                source: design.files[s.file as usize].id,
                range: s.start..s.end,
            };
            let mut found = Diagnostic::error(strict::EARLY_VARIABLE, span(at), message);
            let note = "it is assigned here".to_owned();
            found.related.push((span(d.span(e.assigned)), note));
            out.push((design.files[at.file as usize].path.clone(), found));
        }
    }
    out
}

/// What is refused and why, in words.
fn refused(d: &DesignUnit, r: &Refusal) -> String {
    let unit = &d.unit;
    let what = match r.of {
        Refused::Process(p) => match (&unit.processes[p.index()].label, r.drivers.as_slice()) {
            (Some(l), _) => format!("process {l} has no items"),
            (None, []) => "the process has no items".to_owned(),
            (None, [t]) => format!("the driver of {} has no item", shown(unit, t.of, &t.part)),
            (None, [t, ..]) => format!(
                "the drivers of {} and other signals have no items",
                shown(unit, t.of, &t.part)
            ),
        },
        Refused::Signal(s) => format!("signal {} is refused", shown(unit, s, &[])),
        // Until it is known by its number it is a process.
        Refused::Anonymous(_) => "an actual has no items".to_owned(),
        Refused::Instance(i) => format!("instance {} is refused", unit.instances[i.index()].label),
        Refused::Block(r) => match &unit.regions[r.index()].label {
            Some(l) => format!("block {l} is refused"),
            None => "the block is refused".to_owned(),
        },
    };
    format!("{what}: {}", r.message)
}
