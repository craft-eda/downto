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
mod lower;
mod model;

pub(crate) use lower::design_unit_query;
pub use model::*;

use crate::base::{Diagnostic, FileId, Name, Severity};
use crate::db::{Db, Project, SourceFile};
use crate::elab::{ElabRequest, RootUnit};
use crate::hir::Src;
use crate::index::UnitSource;
use crate::resolve::DeclKey;
use lower::{Lowered, Place};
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
    // Before an error is chosen to explain anything, so that what explains
    // it is in the report.
    crate::base::strict::apply(&mut diagnostics, project.strict(db));
    let Some(RootUnit {
        header,
        configuration,
    }) = elab.root
    else {
        return Ok(DesignReport {
            design: Design::default(),
            diagnostics,
        });
    };
    let lowered = design_unit_query(db, project, header);
    let mut files = Files::new(db, project);
    let placed = place(db, &mut files, &lowered, &mut diagnostics);
    let design = Design {
        configuration,
        units: vec![files.unit(lowered.unit.clone(), placed)],
        top: Some(UnitId(0)),
        files: files.table(),
    };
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

/// A half-open range of bytes of a file of the host.
type Site = (FileId, Bytes<usize>);

/// The places of a unit, before the files of the design are numbered.
struct Placed {
    spans: Vec<Site>,
    explanations: Vec<(&'static str, String, Site)>,
}

/// The source files of the project by id, and those the design names.
struct Files<'a> {
    db: &'a dyn Db,
    all: BTreeMap<FileId, SourceFile>,
    /// The files in the order of the table, by path, library and id.
    named: Vec<(Arc<str>, Name, FileId)>,
}

impl<'a> Files<'a> {
    fn new(db: &'a dyn Db, project: Project) -> Self {
        Self {
            db,
            all: project.files(db).iter().map(|&f| (f.id(db), f)).collect(),
            named: Vec::new(),
        }
    }

    fn path(&self, id: FileId) -> Arc<str> {
        self.all.get(&id).map_or("?".into(), |f| f.path(self.db))
    }

    /// Number the files of `placed` and give the unit its places. The
    /// files are numbered in the order of their paths, which does not
    /// depend on the order the host gave them in.
    fn unit(&mut self, unit: Arc<Unit>, placed: Placed) -> DesignUnit {
        let ids = placed.spans.iter().chain(placed.explanations.iter().map(|e| &e.2));
        let mut named: Vec<(Arc<str>, Name, FileId)> = ids
            .filter_map(|(id, _)| self.all.get(id))
            .map(|f| (f.path(self.db), f.library(self.db), f.id(self.db)))
            .collect();
        named.sort();
        named.dedup();
        self.named = named;
        let span = |(id, range): Site| SourceSpan {
            file: self.named.iter().position(|n| n.2 == id).unwrap_or(0) as u32,
            start: range.start,
            end: range.end,
        };
        DesignUnit {
            unit,
            spans: placed.spans.into_iter().map(span).collect(),
            explanations: placed
                .explanations
                .into_iter()
                .map(|(code, message, at)| Explanation {
                    code,
                    message,
                    span: span(at),
                })
                .collect(),
            children: Vec::new(),
        }
    }

    fn table(self) -> Vec<File> {
        self.named
            .into_iter()
            .map(|(path, library, id)| File { id, path, library })
            .collect()
    }
}

/// Find the places of a unit, and the diagnostic that explains each thing
/// it does not know: the error of an earlier stage, or a warning of this
/// one, which joins `diagnostics`.
fn place(
    db: &dyn Db,
    files: &mut Files<'_>,
    lowered: &Lowered,
    diagnostics: &mut Vec<(Arc<str>, Diagnostic)>,
) -> Placed {
    let unit = &lowered.unit;
    let start = |u: UnitSource| -> Site { (u.file.id(db), 0..0) };
    let spans: Vec<Site> = lowered
        .places
        .iter()
        .map(|p| match p {
            Place::Unit(u) => unit_name(db, *u).map_or(start(*u), |r| (u.file.id(db), r)),
            Place::Decl(k) => crate::resolve::decl_span(db, k)
                .map_or(start(k.arena.unit()), |s| (s.source, s.range)),
        })
        .collect();
    let mut explanations = Vec::with_capacity(unit.unknowns.len());
    for u in &unit.unknowns {
        let at = spans[u.span.index()].clone();
        let earlier = match (u.reason, &lowered.places[u.span.index()]) {
            (Reason::Error, Place::Decl(k)) => error_within(db, k, diagnostics),
            _ => None,
        };
        explanations.push(earlier.unwrap_or_else(|| {
            let mut d = Diagnostic::error(
                code::UNKNOWN,
                crate::Span {
                    source: at.0,
                    range: at.1.clone(),
                },
                format!(
                    "{} (in {}.{}({}))",
                    u.message, unit.library, unit.entity, unit.architecture
                ),
            );
            d.severity = Severity::Warning;
            let entry = (d.code, d.message.clone(), at);
            diagnostics.push((files.path(entry.2.0), d));
            entry
        }));
    }
    Placed {
        spans,
        explanations,
    }
}

/// The defining name of a design unit.
fn unit_name(db: &dyn Db, unit: UnitSource) -> Option<Bytes<usize>> {
    let node = crate::index::ast_id_map(db, unit.file)
        .ptr(unit.ast)?
        .to_node(&crate::db::parse(db, unit.file).tree)?;
    let name = crate::syntax::ast::LibraryUnit::cast(node)?.name()?;
    Some(name.text_range())
}

/// The error reported within the declaration of `key`. One declaration can
/// declare several names, and an error that names this one comes first.
fn error_within(
    db: &dyn Db,
    key: &DeclKey,
    diagnostics: &[(Arc<str>, Diagnostic)],
) -> Option<(&'static str, String, Site)> {
    let unit = key.arena.unit();
    let (file, ast, body) = crate::infer::split(key.arena);
    let table = crate::resolve::table_query(db, file, ast, body);
    let Src::Ast(node) = crate::hir::item_tree(db, unit).decl(table.find(key)?).src else {
        return None;
    };
    let range = crate::index::ast_id_map(db, file).ptr(node)?.range.clone();
    let id = file.id(db);
    let mut within = diagnostics.iter().map(|(_, d)| d).filter(|d| {
        d.severity == Severity::Error
            && d.span.source == id
            && range.start <= d.span.range.start
            && d.span.range.end <= range.end
    });
    let names = |d: &&Diagnostic| {
        d.message
            .split_whitespace()
            .any(|w| w == key.name.as_str())
    };
    let found = within.clone().find(names).or_else(|| within.next())?;
    Some((
        found.code,
        found.message.clone(),
        (found.span.source, found.span.range.clone()),
    ))
}
