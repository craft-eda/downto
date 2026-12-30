//! The design stage: the elaborated design handed to a consumer as typed,
//! versioned data (DS-1 to DS-14, decisions 0059 and 0062).
//!
//! [`Session::design`](crate::api::Session::design) returns a
//! [`DesignReport`], whose [`Design`] is the data described in the `model`
//! module; [`crate::dump::design`] and [`crate::dump::design_json`] print it.
//! What hardware a process describes, how values are encoded in bits and
//! which memories to build are the consumer's to decide (DT-01).
//!
//! The stage elaborates nothing itself. It reads the headers of the
//! instances the walk of the hierarchy met, and one query per header lowers
//! it to a [`Unit`] free of byte offsets. The report then finds the
//! instances that share a unit, and gives each unit its places in the texts
//! and a diagnostic for each thing that is not known.
mod cause;
mod lower;
mod model;

#[cfg(test)]
pub(crate) use lower::declaration_names;
pub(crate) use lower::{
    Implicit, ImplicitKind, Limits, Lowered, Site as MapSite, design_unit_query, evaluated, value,
};
pub use model::*;

use crate::base::{Diagnostic, FastMap, FastSet, FileId, Severity};
use crate::db::{Db, Project, SourceFile};
use crate::elab::{ElabRequest, OpenPorts, RootUnit, unit_name, unit_node};
use crate::eval::Stop;
use cause::{Causes, Path};
use lower::{Broken, Gap, NOT_CALLED, Place, Tie};
use std::collections::BTreeMap;
use std::ops::Range as Bytes;
use std::sync::Arc;

/// The name of the format the dumps begin with.
pub const FORMAT: &str = "downto-design";

/// The version of the format. It grows with every change to what a reader
/// of the version before relies on (DS-1).
pub const VERSION: u32 = 5;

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
    Ok(report_with(db, project, req)?.0)
}

/// The same with the lowered units of the design, which say what associations
/// need beside their connections.
pub(crate) fn report_with(
    db: &dyn Db,
    project: Project,
    req: &ElabRequest,
) -> Result<(DesignReport, Vec<Arc<Lowered>>), String> {
    let elab = crate::elab::report_with(db, project, req, true)?;
    let mut diagnostics = elab.diagnostics;
    let (design, lowered) = match elab.root {
        Some(root) => design(db, project, req, &root, &mut diagnostics).unwrap_or_else(|broken| {
            diagnostics.push(internal(db, &root, broken));
            Default::default()
        }),
        None => Default::default(),
    };
    crate::base::strict::apply(&mut diagnostics, project.strict(db));
    sort(&mut diagnostics);
    let report = DesignReport {
        design,
        diagnostics,
    };
    Ok((report, lowered))
}

fn design(
    db: &dyn Db,
    project: Project,
    req: &ElabRequest,
    root: &RootUnit,
    diagnostics: &mut Vec<(Arc<str>, Diagnostic)>,
) -> Result<(Design, Vec<Arc<Lowered>>), Broken> {
    let limits = Limits {
        policy: req.arch_default,
        instances: req.max_instances,
    };
    let files = Files::new(db, project);
    let mut places = Places::new(&files, diagnostics);
    let units = units(root, limits, &mut places)?;
    let mut placed = Vec::with_capacity(units.len());
    for (lowered, _, given) in &units {
        places.causes.enter(given.clone());
        placed.push(places.of(lowered)?);
    }
    let warnings = places.warnings;
    let units: Vec<_> = units.into_iter().map(|(l, c, _)| (l, c)).collect();
    diagnostics.extend(warnings);
    let (files, spans) = numbered(db, placed);
    let lowered = units.iter().map(|(l, _)| l.clone()).collect();
    let units: Vec<DesignUnit> = units
        .into_iter()
        .zip(spans)
        .map(|((lowered, children), (spans, explanations))| DesignUnit {
            unit: lowered.unit.clone(),
            spans,
            explanations,
            children,
        })
        .collect();
    let design = Design {
        files,
        configuration: root.configuration.clone(),
        top: Some(UnitId(units.len() as u32 - 1)),
        units,
    };
    Ok((design, lowered))
}

/// Put diagnostics in the order of a report: by place, then code and message.
pub(crate) fn sort(diagnostics: &mut [(Arc<str>, Diagnostic)]) {
    diagnostics.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
}

/// A lowered unit with the unit of each of its [`ChildId`]s and its first
/// instance.
type Bound<'a> = (Arc<Lowered>, Vec<UnitId>, cause::Unit<'a>);

/// The units of the hierarchy, each after those it instantiates: one for
/// the instances whose units, whose children and what those depend on beside
/// ([`Tie`]) are the same (DS-2).
fn units<'a>(
    root: &RootUnit,
    limits: Limits,
    places: &mut Places<'a>,
) -> Result<Vec<Bound<'a>>, Broken> {
    let (db, project) = (places.files.db, places.files.project);
    /// An instance whose children are being lowered.
    struct Open<'a> {
        node: usize,
        lowered: Arc<Lowered>,
        /// The number of its content with what it depends on beside.
        who: u32,
        children: Vec<UnitId>,
        /// Known once a unit at or below it is new.
        unit: Option<cause::Unit<'a>>,
    }
    let mut out: Vec<Bound<'a>> = Vec::new();
    // The lowered units, by address and by content.
    let mut addresses: FastMap<usize, (Arc<Lowered>, u32)> = FastMap::default();
    let mut contents: FastMap<Arc<Lowered>, u32> = FastMap::default();
    // Those with the instance or block each is tied to, by its number.
    let mut tied: FastMap<(u32, Option<(u32, Tie)>), u32> = FastMap::default();
    let mut known: FastMap<(u32, Vec<UnitId>), UnitId> = FastMap::default();
    let open = |node: usize, above: &OpenPorts| -> Result<Open<'a>, Broken> {
        let Some(n) = root.nodes.get(node) else {
            return Err(Broken("an instance is not in the hierarchy".to_owned()));
        };
        let lowered =
            design_unit_query(db, project, n.header.clone(), above.clone(), n.cut, limits)?;
        Ok(Open {
            node,
            children: Vec::with_capacity(lowered.kids.len()),
            lowered,
            who: 0,
            unit: None,
        })
    };
    let mut intern = |o: &mut Open<'a>, tie: Option<(u32, Tie)>| {
        let address = Arc::as_ptr(&o.lowered) as usize;
        let (lowered, content) = addresses.entry(address).or_insert_with(|| {
            let next = contents.len() as u32;
            let content = *contents.entry(o.lowered.clone()).or_insert(next);
            (o.lowered.clone(), content)
        });
        debug_assert!(Arc::ptr_eq(lowered, &o.lowered));
        let next = tied.len() as u32;
        o.who = *tied.entry((*content, tie)).or_insert(next);
    };
    let none = OpenPorts::default();
    let mut first = open(0, &root.open)?;
    intern(&mut first, None);
    let path = Path::new(&crate::elab::root_path(&first.lowered.unit.entity));
    first.unit = Some(places.causes.root(&first.lowered, path));
    let mut stack = vec![first];
    while let Some(top) = stack.last() {
        db.note_steps("design walk", 1);
        if let Some(kid) = top.lowered.kids.get(top.children.len()) {
            let tie = kid.tie.map(|t| (top.who, t));
            let node = root.nodes[top.node].kids.get(kid.node as usize).copied();
            let Some(node) = node.flatten() else {
                return Err(Broken("an instance has no design entity".to_owned()));
            };
            let mut next = open(node as usize, &none)?;
            intern(&mut next, tie);
            stack.push(next);
            continue;
        }
        let key = (top.who, top.children.clone());
        let id = match known.get(&key) {
            Some(&id) => id,
            None => {
                let id = UnitId(out.len() as u32);
                let from = stack.iter().rposition(|o| o.unit.is_some()).unwrap_or(0);
                for i in from + 1..stack.len() {
                    let above = &stack[i - 1];
                    // The instance being lowered is the next child.
                    let child = above.children.len();
                    let unit = above.unit.clone().unwrap_or_default();
                    stack[i].unit = Some(places.causes.child(&unit, child, &stack[i].lowered));
                }
                let unit = stack.last().and_then(|o| o.unit.clone());
                let lowered = stack[stack.len() - 1].lowered.clone();
                out.push((lowered, key.1.clone(), unit.unwrap_or_default()));
                known.insert(key, id);
                id
            }
        };
        stack.pop();
        if let Some(above) = stack.last_mut() {
            above.children.push(id);
        }
    }
    Ok(out)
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

/// The places and explanations of a unit in the files of a design.
type Numbered = (Vec<SourceSpan>, Vec<Explanation>);

/// The files the places of the units lie in, and the places in them. The
/// files are in the order of their paths, which does not depend on the
/// order the host gave them in.
fn numbered(db: &dyn Db, placed: Vec<Placed>) -> (Vec<File>, Vec<Numbered>) {
    let mut met: FastSet<SourceFile> = FastSet::default();
    for p in &placed {
        met.extend(p.spans.iter().map(|(f, _)| *f));
        met.extend(p.explanations.iter().map(|e| e.3.0));
    }
    let mut files: Vec<File> = met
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
    let units = placed
        .into_iter()
        .map(|p| {
            let spans = p.spans.into_iter().map(span).collect();
            let explanations = p.explanations.into_iter();
            let explanations = explanations
                .map(|(reason, code, message, at)| Explanation {
                    reason,
                    code,
                    message,
                    span: span(at),
                })
                .collect();
            (spans, explanations)
        })
        .collect();
    (files, units)
}

/// Finds the places of the units of a design, and the diagnostic that
/// explains each thing they do not know: the error of an earlier stage, or a
/// warning of this one. Units of one design entity share most of both.
struct Places<'a> {
    files: &'a Files<'a>,
    nodes: crate::resolve::Nodes,
    causes: Causes<'a>,
    found: FastMap<Place, Site>,
    errors: FastMap<Gap, Option<(SourceFile, &'a Diagnostic)>>,
    warned: FastSet<(Site, String)>,
    warnings: Vec<(Arc<str>, Diagnostic)>,
}

impl<'a> Places<'a> {
    fn new(files: &'a Files<'a>, diagnostics: &'a [(Arc<str>, Diagnostic)]) -> Self {
        Self {
            files,
            nodes: crate::resolve::Nodes::default(),
            causes: Causes::new(files, diagnostics),
            found: FastMap::default(),
            errors: FastMap::default(),
            warned: FastSet::default(),
            warnings: Vec::new(),
        }
    }

    fn site(&mut self, p: &Place) -> Result<Site, Broken> {
        if let Some(site) = self.found.get(p) {
            return Ok(site.clone());
        }
        let site = match self.found_in_source(p) {
            Some(site) => site,
            None => match p {
                Place::Or(_, other) => self.site(other)?,
                _ => return Err(Broken(format!("{p:?} has no place"))),
            },
        };
        self.found.insert(p.clone(), site.clone());
        Ok(site)
    }

    fn found_in_source(&self, p: &Place) -> Option<Site> {
        let db = self.files.db;
        let (file, range) = match p {
            Place::Or(first, _) => return self.found_in_source(first),
            Place::Unit(u) => (u.file, unit_name(db, *u)),
            Place::Decl(k) => (
                k.arena.unit().file,
                crate::resolve::decl_span_in(db, &self.nodes, k).map(|s| s.range),
            ),
            Place::Label(arena, s) => (
                arena.unit().file,
                crate::resolve::label_span(db, &self.nodes, *arena, *s),
            ),
            Place::Stmt(arena, s) => (
                arena.unit().file,
                crate::elab::place(db, *arena, crate::eval::Loc::Stmt(*s)),
            ),
            Place::Expr(arena, x) => (
                arena.unit().file,
                crate::elab::place(db, *arena, crate::eval::Loc::Expr(*x)),
            ),
        };
        Some((file, range?))
    }

    fn of(&mut self, lowered: &Lowered) -> Result<Placed, Broken> {
        let db = self.files.db;
        let unit = &lowered.unit;
        let spans = lowered
            .places
            .iter()
            .map(|p| self.site(p))
            .collect::<Result<Vec<Site>, Broken>>()?;
        let mut explanations = Vec::with_capacity(unit.unknowns.len());
        for (u, (gap, within)) in unit.unknowns.iter().zip(&lowered.gaps) {
            // An error is kept for the gap where that alone decides.
            let error = match self.errors.get(gap).filter(|_| self.causes.given_all()) {
                Some(e) => *e,
                None => {
                    let (e, same) = self.causes.of(gap, within);
                    if same {
                        self.errors.insert(gap.clone(), e);
                    }
                    e
                }
            };
            if let Some((file, d)) = error {
                let at = (file, d.span.range.clone());
                explanations.push((Reason::Error, d.code, d.message.clone(), at));
                continue;
            }
            let (reason, why) = why(gap);
            let at = spans[u.span.index()].clone();
            let message = format!(
                "{} {why} (in {}.{}({}))",
                u.what, unit.library, unit.entity, unit.architecture
            );
            // The units of one design entity lack much the same.
            if self.warned.insert((at.clone(), message.clone())) {
                let span = crate::Span {
                    source: at.0.id(db),
                    range: at.1.clone(),
                };
                let mut d = Diagnostic::error(code::UNKNOWN, span, message.clone());
                d.severity = Severity::Warning;
                self.warnings.push((at.0.path(db), d));
            }
            explanations.push((reason, code::UNKNOWN, message, at));
        }
        Ok(Placed {
            spans,
            explanations,
        })
    }
}

/// Why something no error explains is not known, in words after it.
fn why(gap: &Gap) -> (Reason, String) {
    let evaluated = |stop: &Stop| {
        let word = match stop {
            Stop::Failed => "failed",
            Stop::NotStatic(why) => why.word(),
        };
        format!("is not evaluated ({word})")
    };
    match gap {
        Gap::Open => (
            Reason::Unconstrained,
            "is open, and no actual gives it (LRM 5.3.2.2, 14.2)".to_owned(),
        ),
        Gap::Denoted(..) => (Reason::Unsupported, "is not elaborated".to_owned()),
        Gap::Calls(_) => (Reason::Unsupported, NOT_CALLED.to_owned()),
        Gap::Binding { .. } => (
            Reason::Unsupported,
            "is an expression of a binding indication, which is not lowered".to_owned(),
        ),
        Gap::Unsupported(why) => (Reason::Unsupported, (*why).to_owned()),
        Gap::Read {
            limit: Some(why), ..
        } => (Reason::Unsupported, (*why).to_owned()),
        Gap::Stopped { stop, .. } | Gap::Read { stop, .. } => {
            (Reason::Unsupported, evaluated(stop))
        }
        Gap::Reported { code, .. } => (
            Reason::Unsupported,
            format!("is not elaborated, as {code} says"),
        ),
        Gap::Limit { .. } => (
            Reason::Unsupported,
            "is beyond a limit of the elaboration".to_owned(),
        ),
    }
}
