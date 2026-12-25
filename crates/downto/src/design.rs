//! The design stage: the elaborated design handed to a consumer as typed,
//! versioned data (DS-1 to DS-14, decision 0059).
//!
//! [`Session::design`](crate::api::Session::design) returns a
//! [`DesignReport`], whose [`Design`] is the data described in the `model`
//! module; [`crate::dump::design`] and [`crate::dump::design_json`] print it.
//! What hardware a process describes, how values are encoded in bits and
//! which memories to build are the consumer's to decide (DT-01).
//!
//! The stage elaborates nothing itself. It reads the header elaboration
//! gave the root, and one query per header lowers it to a [`Unit`] free of
//! byte offsets. The report then gives each unit its places in the texts
//! and a diagnostic for each thing that is not known.
mod cause;
mod lower;
mod model;

#[cfg(test)]
pub(crate) use lower::declaration_names;
pub(crate) use lower::design_unit_query;
pub use model::*;

use crate::base::{Diagnostic, FastMap, FastSet, FileId, Severity};
use crate::db::{Db, Project, SourceFile};
use crate::elab::{ElabRequest, RootUnit};
use crate::eval::Stop;
use crate::index::UnitSource;
use cause::Causes;
use lower::{Broken, Gap, Lowered, Place};
use std::collections::BTreeMap;
use std::ops::Range as Bytes;
use std::sync::Arc;

/// The name of the format the dumps begin with.
pub const FORMAT: &str = "downto-design";

/// The version of the format. It grows with every change to what a reader
/// of the version before relies on (DS-1).
pub const VERSION: u32 = 1;

/// Diagnostic codes of the design stage.
pub mod code {
    /// A value, subtype or part of the design that is not known, with the
    /// reason, where no earlier diagnostic says why: a warning.
    pub const UNKNOWN: &str = "DT0600";
    /// A fault of the tool: the results of earlier stages contradict each
    /// other, and there is no design.
    pub const INTERNAL: &str = "DT0601";
}

/// A design with the diagnostics of every stage up to this one, sorted.
#[derive(Debug, Clone, Default)]
pub struct DesignReport {
    pub design: Design,
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
}

/// Elaborate the hierarchy `req` names and lower it. An error is a usage
/// error, as for [`crate::elab::report`].
pub(crate) fn report(
    db: &dyn Db,
    project: Project,
    req: &ElabRequest,
) -> Result<DesignReport, String> {
    let elab = crate::elab::report(db, project, req)?;
    let mut diagnostics = elab.diagnostics;
    let design = match elab.root {
        Some(root) => {
            let files = Files::new(db, project);
            design_unit_query(db, project, root.header.clone(), root.open.clone())
                .and_then(|lowered| design(&files, &root, &lowered, &mut diagnostics))
                .unwrap_or_else(|broken| {
                    diagnostics.push(internal(db, &root, broken));
                    Design::default()
                })
        }
        None => Design::default(),
    };
    crate::base::strict::apply(&mut diagnostics, project.strict(db));
    diagnostics.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    Ok(DesignReport {
        design,
        diagnostics,
    })
}

fn design(
    files: &Files<'_>,
    root: &RootUnit,
    lowered: &Lowered,
    diagnostics: &mut Vec<(Arc<str>, Diagnostic)>,
) -> Result<Design, Broken> {
    let placed = place(files, lowered, diagnostics)?;
    let (files, unit) = numbered(files.db, lowered.unit.clone(), placed);
    Ok(Design {
        files,
        configuration: root.configuration.clone(),
        units: vec![unit],
        top: Some(UnitId(0)),
    })
}

/// The report of a fault of the tool, at the root.
fn internal(db: &dyn Db, root: &RootUnit, Broken(what): Broken) -> (Arc<str>, Diagnostic) {
    let entity = root.header.entity;
    let span = crate::Span {
        source: entity.file.id(db),
        range: unit_name(db, entity).unwrap_or(0..0),
    };
    let message = format!("internal error, there is no design: {what}");
    (
        entity.file.path(db),
        Diagnostic::error(code::INTERNAL, span, message),
    )
}

/// A half-open range of bytes of a file.
type Site = (SourceFile, Bytes<usize>);

/// The places of a unit, before the files of the design are numbered.
struct Placed {
    spans: Vec<Site>,
    explanations: Vec<(Reason, &'static str, String, Site)>,
}

/// The source files of the project by id.
struct Files<'a> {
    db: &'a dyn Db,
    project: Project,
    all: BTreeMap<FileId, SourceFile>,
}

impl<'a> Files<'a> {
    fn new(db: &'a dyn Db, project: Project) -> Self {
        Self {
            db,
            project,
            all: project.files(db).iter().map(|&f| (f.id(db), f)).collect(),
        }
    }
}

/// The files of `placed`, and the unit with its places in them. The files
/// are in the order of their paths, which does not depend on the order the
/// host gave them in.
fn numbered(db: &dyn Db, unit: Arc<Unit>, placed: Placed) -> (Vec<File>, DesignUnit) {
    let sites = placed
        .spans
        .iter()
        .chain(placed.explanations.iter().map(|e| &e.3));
    let mut files: Vec<File> = sites
        .map(|(f, _)| f)
        .collect::<FastSet<_>>()
        .into_iter()
        .map(|f| File {
            id: f.id(db),
            path: f.path(db),
            library: f.library(db),
        })
        .collect();
    files.sort_by(|a, b| (&a.path, &a.library, a.id).cmp(&(&b.path, &b.library, b.id)));
    let numbers: FastMap<FileId, u32> = (0..).zip(&files).map(|(i, f)| (f.id, i)).collect();
    let span = |(file, range): Site| SourceSpan {
        file: numbers[&file.id(db)],
        start: range.start,
        end: range.end,
    };
    let unit = DesignUnit {
        unit,
        spans: placed.spans.into_iter().map(span).collect(),
        explanations: placed
            .explanations
            .into_iter()
            .map(|(reason, code, message, at)| Explanation {
                reason,
                code,
                message,
                span: span(at),
            })
            .collect(),
        children: Vec::new(),
    };
    (files, unit)
}

/// Find the places of a unit, and the diagnostic that explains each thing
/// it does not know: the error of an earlier stage, or a warning of this
/// one, which joins `diagnostics`.
fn place(
    files: &Files<'_>,
    lowered: &Lowered,
    diagnostics: &mut Vec<(Arc<str>, Diagnostic)>,
) -> Result<Placed, Broken> {
    let db = files.db;
    let unit = &lowered.unit;
    let spans = lowered
        .places
        .iter()
        .map(|p| {
            let (file, range) = match p {
                Place::Unit(u) => (u.file, unit_name(db, *u)),
                Place::Decl(k) => (
                    k.arena.unit().file,
                    crate::resolve::decl_span(db, k).map(|s| s.range),
                ),
            };
            match range {
                Some(r) => Ok((file, r)),
                None => Err(Broken(format!("{p:?} has no place"))),
            }
        })
        .collect::<Result<Vec<Site>, Broken>>()?;
    let mut explanations = Vec::with_capacity(unit.unknowns.len());
    let mut warnings = Vec::new();
    let causes = Causes::new(files, diagnostics);
    for (u, gap) in unit.unknowns.iter().zip(&lowered.gaps) {
        if let Some((file, d)) = causes.of(gap) {
            let at = (file, d.span.range.clone());
            explanations.push((Reason::Error, d.code, d.message.clone(), at));
            continue;
        }
        let (reason, why) = match gap {
            Gap::Open => (
                Reason::Unconstrained,
                "is open, and no actual gives it (LRM 5.3.2.2, 14.2)".to_owned(),
            ),
            Gap::Unsupported(why) => (Reason::Unsupported, (*why).to_owned()),
            Gap::Stopped { stop, .. } => {
                let word = match stop {
                    Stop::Failed => "failed",
                    Stop::NotStatic(why) => why.word(),
                };
                (Reason::Unsupported, format!("is not evaluated ({word})"))
            }
        };
        let at = spans[u.span.index()].clone();
        let span = crate::Span {
            source: at.0.id(db),
            range: at.1.clone(),
        };
        let message = format!(
            "{} {why} (in {}.{}({}))",
            u.what, unit.library, unit.entity, unit.architecture
        );
        let mut d = Diagnostic::error(code::UNKNOWN, span, message.clone());
        d.severity = Severity::Warning;
        warnings.push((at.0.path(db), d));
        explanations.push((reason, code::UNKNOWN, message, at));
    }
    diagnostics.extend(warnings);
    Ok(Placed {
        spans,
        explanations,
    })
}

/// The defining name of a design unit.
fn unit_name(db: &dyn Db, unit: UnitSource) -> Option<Bytes<usize>> {
    let name = crate::syntax::ast::LibraryUnit::cast(unit_node(db, unit)?)?.name()?;
    Some(name.text_range())
}

fn unit_node(db: &dyn Db, unit: UnitSource) -> Option<crate::syntax::SyntaxNode> {
    crate::index::ast_id_map(db, unit.file)
        .ptr(unit.ast)?
        .to_node(&crate::db::parse(db, unit.file).tree)
}
