//! The diagnostics of one file, equal to those [`super::report`] gives with
//! its span in that file, assembled from memoised parts so that an edit
//! costs in proportion to what it invalidates rather than to the size of
//! the project.
//!
//! [`super::report`] walks every unit of the project and formats every
//! declaration. Here each unit's diagnostics are a query of their own,
//! [`unit_diagnostics_query`], and each file's a query over its units,
//! [`file_diagnostics_query`]. What crosses files is kept free of byte
//! offsets, so an edit inside a body leaves it unchanged: the index's
//! [`index::structure`], the units each unit's names use
//! ([`unit_links_query`]) and the dependency graph, cycles and other facts
//! built from them ([`project_links`]). [`affected`] names the files whose
//! diagnostics an edit of some files can change.
use super::{EvalMetrics, arenas, obligations, source_map};
use crate::base::{Diagnostic, FastMap, Name, Span};
use crate::db::{Db, Origin, Project, SourceFile, parse};
use crate::eval::{self, arena_values};
use crate::index::{self, FileAstId, Issue, UnitSource, file_units};
use crate::resolve::{self, Arena};
use crate::ty;
use std::sync::Arc;

/// A primary unit and its secondary units: library and primary unit name.
type Group = (Name, Name);

/// The diagnostics of one design unit and its bodies, by stage, each list
/// in the order [`super::report`] adds them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnitDiagnostics {
    /// Lowering, then resolution.
    pub bind: Vec<Diagnostic>,
    pub types: Vec<Diagnostic>,
    /// With whether a lexical or syntax error within its range drops it.
    pub exprs: Vec<(Diagnostic, bool)>,
    pub eval: Vec<Diagnostic>,
}

/// The diagnostics of the unit `ast` of `file`.
#[salsa::tracked(returns(clone))]
pub fn unit_diagnostics_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<UnitDiagnostics> {
    db.note_execution("unit diagnostics");
    let unit = UnitSource { file, ast };
    let bind = ty::unit_bind_report(db, project, unit);
    Arc::new(UnitDiagnostics {
        bind: bind.lowering.iter().chain(&bind.resolution).cloned().collect(),
        types: ty::unit_diagnostics(db, project, unit),
        exprs: crate::infer::unit_diagnostics(db, project, unit),
        eval: eval_diagnostics(db, project, unit),
    })
}

/// The diagnostics of evaluating the declarations of one unit, as
/// [`super::report`] gives them.
fn eval_diagnostics(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<Diagnostic> {
    let file_id = unit.file.id(db);
    let mut out = Vec::new();
    let mut metrics = EvalMetrics::default();
    for arena in arenas(db, unit) {
        let values = arena_values(db, project, arena);
        let mut issues = values.issues.clone();
        issues.extend(eval::instance_issues(db, project, arena));
        issues.extend(obligations(db, project, arena, &values, &mut metrics));
        if issues.is_empty() {
            continue;
        }
        let map = source_map(db, arena);
        for issue in issues {
            let range = map.expr_node(issue.expr).map_or(0..0, |(s, e, _)| s..e);
            let mut d = Diagnostic::error(
                issue.code,
                Span {
                    source: file_id,
                    range,
                },
                issue.message,
            );
            d.severity = issue.severity;
            if let Some((at, loc)) = issue.related {
                let m = source_map(db, at);
                let node = match loc {
                    eval::Loc::Expr(x) => m.expr_node(x),
                    eval::Loc::Stmt(s) => m.stmt_node(s),
                    eval::Loc::Region(_) => None,
                };
                if let Some((s, e, _)) = node {
                    let source = match at {
                        Arena::Unit(u) => u.file,
                        Arena::Body(b) => b.unit().file,
                    };
                    d.related.push((
                        Span {
                            source: source.id(db),
                            range: s..e,
                        },
                        if issue.severity == eval::Severity::Warning
                            || crate::base::strict::row(issue.code).is_some()
                        {
                            "reported here"
                        } else {
                            "evaluation stopped here"
                        }
                        .to_owned(),
                    ));
                }
            }
            out.push(d);
        }
    }
    out
}

/// The units other than itself that the names of the unit `ast` of `file`
/// use, in the order of their first use. Free of byte offsets.
#[salsa::tracked(returns(clone))]
pub fn unit_links_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<Vec<UnitSource>> {
    db.note_execution("unit links");
    let unit = UnitSource { file, ast };
    let report = ty::unit_bind_report(db, project, unit);
    Arc::new(
        resolve::used_units(unit, &report.uses)
            .into_iter()
            .map(|(u, _)| u)
            .collect(),
    )
}

/// The messages of the circular dependencies that lowering and resolution
/// of the unit `ast` of `file` report.
#[salsa::tracked(returns(clone))]
pub fn unit_cycle_notes_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<Vec<String>> {
    db.note_execution("unit cycle notes");
    let report = ty::unit_bind_report(db, project, UnitSource { file, ast });
    Arc::new(
        report
            .lowering
            .iter()
            .chain(&report.resolution)
            .filter(|d| d.code == index::code::DEPENDENCY_CYCLE)
            .map(|d| d.message.clone())
            .collect(),
    )
}

/// A circular dependency among primary units through names that the index
/// does not see, reported at its first unit's use of the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle {
    pub start: UnitSource,
    pub next: UnitSource,
    /// The units of the cycle, the first repeated at the end.
    pub ids: Vec<String>,
}

/// What crosses files, free of byte offsets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Links {
    /// The host files holding units of each group.
    files: FastMap<Group, Vec<SourceFile>>,
    /// The groups of the units of each host file.
    groups: FastMap<SourceFile, Vec<Group>>,
    /// The groups whose units use a unit of each group.
    dependents: FastMap<Group, Vec<Group>>,
    /// Cycles whether or not some stage already reports them.
    cycles: Vec<Cycle>,
    /// The index's issues by the file of their site.
    issues: FastMap<SourceFile, Vec<Issue>>,
    /// Host files sharing a path with another, by path.
    same_path: FastMap<Arc<str>, Vec<SourceFile>>,
}

fn push_new<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}

/// The [`Links`] of the host's files.
#[salsa::tracked(returns(clone))]
pub fn project_links(db: &dyn Db, project: Project) -> Arc<Links> {
    db.note_execution("links");
    let structure = index::structure(db, project);
    let mut out = Links::default();
    let group_of: FastMap<UnitSource, Group> = structure
        .units
        .iter()
        .map(|u| (u.source, (u.id.library.clone(), u.id.primary.clone())))
        .collect();
    for u in structure.units.iter().filter(|u| !u.bundled) {
        let g = (u.id.library.clone(), u.id.primary.clone());
        push_new(out.files.entry(g.clone()).or_default(), u.source.file);
        push_new(out.groups.entry(u.source.file).or_default(), g.clone());
        let linked = unit_links_query(db, project, u.source.file, u.source.ast);
        let used = linked.iter().filter_map(|v| match group_of.get(v) {
            Some(g) => Some(g.clone()),
            None => resolve::unit_id(db, *v).map(|id| (id.library, id.primary)),
        });
        for d in u.uses.iter().cloned().chain(used) {
            if d != g {
                out.dependents.entry(d).or_default().push(g.clone());
            }
        }
    }
    for list in out.dependents.values_mut() {
        list.sort();
        list.dedup();
    }
    for issue in &structure.issues {
        out.issues
            .entry(issue.site.unit.file)
            .or_default()
            .push(issue.clone());
    }
    let mut by_path: FastMap<Arc<str>, Vec<SourceFile>> = FastMap::default();
    // The graph of `resolve::report_with`: the host's primary units, sorted
    // like its units.
    let mut graph = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        let path = file.path(db);
        by_path.entry(path.clone()).or_default().push(file);
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = resolve::unit_id(db, unit) else {
                continue;
            };
            if resolve::is_primary(s.kind) {
                let key = (id.library, id.primary, id.secondary, path.clone(), s.ordinal);
                graph.push((key, unit));
            }
        }
    }
    out.same_path = by_path.into_iter().filter(|(_, f)| f.len() > 1).collect();
    graph.sort_by(|a, b| a.0.cmp(&b.0));
    let at: FastMap<UnitSource, usize> = graph.iter().enumerate().map(|(i, n)| (n.1, i)).collect();
    let edges: Vec<Vec<usize>> = graph
        .iter()
        .map(|(_, unit)| {
            let mut e: Vec<usize> = unit_links_query(db, project, unit.file, unit.ast)
                .iter()
                .filter_map(|u| at.get(u).copied())
                .collect();
            e.sort_unstable();
            e
        })
        .collect();
    for cycle in resolve::shortest_cycles(&edges) {
        let start = cycle[0];
        let next = cycle.get(1).copied().unwrap_or(start);
        out.cycles.push(Cycle {
            start: graph[start].1,
            next: graph[next].1,
            ids: resolve::cycle_ids(db, &cycle, |i| graph[i].1),
        });
    }
    Arc::new(out)
}

/// The messages of the circular dependencies the index, lowering and
/// resolution report, which [`super::report`] does not report again.
#[salsa::tracked(returns(clone))]
pub fn cycle_notes(db: &dyn Db, project: Project) -> Arc<Vec<String>> {
    db.note_execution("cycle notes");
    let mut out: Vec<String> = index::structure(db, project)
        .issues
        .iter()
        .filter(|i| i.code == index::code::DEPENDENCY_CYCLE)
        .map(|i| i.message.clone())
        .collect();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            if resolve::unit_id(db, unit).is_some() {
                out.extend(unit_cycle_notes_query(db, project, file, s.ast).iter().cloned());
            }
        }
    }
    Arc::new(out)
}

/// The host files whose diagnostics an edit of `edited` can change, those
/// included: the files of every unit that depends, directly or not, on a
/// unit of an edited file or on a unit sharing its primary unit, and the
/// files where cycles are reported. An edit that changes
/// [`index::structure`] can change any file's diagnostics.
pub fn affected(db: &dyn Db, project: Project, edited: &[SourceFile]) -> Vec<SourceFile> {
    let links = project_links(db, project);
    let mut files: Vec<SourceFile> = Vec::new();
    let mut listed: std::collections::HashSet<SourceFile> = std::collections::HashSet::new();
    let mut add = |f: SourceFile, files: &mut Vec<SourceFile>| {
        if listed.insert(f) {
            files.push(f);
        }
    };
    for &f in edited {
        add(f, &mut files);
    }
    let mut seen: std::collections::HashSet<&Group> = std::collections::HashSet::new();
    let mut queue: Vec<&Group> = Vec::new();
    for f in edited {
        for g in links.groups.get(f).into_iter().flatten() {
            if seen.insert(g) {
                queue.push(g);
            }
        }
    }
    while let Some(g) = queue.pop() {
        for f in links.files.get(g).into_iter().flatten() {
            add(*f, &mut files);
        }
        for d in links.dependents.get(g).into_iter().flatten() {
            if seen.insert(d) {
                queue.push(d);
            }
        }
    }
    for c in &links.cycles {
        add(c.start.file, &mut files);
    }
    files
}

fn sort(list: &mut Vec<Diagnostic>) {
    list.sort_by(|a, b| {
        (a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    list.dedup();
}

/// The diagnostics of one file's stages: the index's, sorted, then the
/// lists of its units.
struct Stages {
    index: Vec<Diagnostic>,
    units: Vec<Arc<UnitDiagnostics>>,
}

fn stages(db: &dyn Db, project: Project, links: &Links, file: SourceFile) -> Stages {
    let mut index: Vec<Diagnostic> = parse(db, file)
        .diagnostics
        .iter()
        .map(Diagnostic::from)
        .collect();
    for issue in links.issues.get(&file).into_iter().flatten() {
        index.push(index::issue_diagnostic(db, issue).1);
    }
    sort(&mut index);
    let mut units = Vec::new();
    for s in file_units(db, file).units().iter() {
        if resolve::unit_id(db, UnitSource { file, ast: s.ast }).is_some() {
            units.push(unit_diagnostics_query(db, project, file, s.ast));
        }
    }
    Stages { index, units }
}

fn syntax(d: &Diagnostic) -> bool {
    d.code.starts_with("DT00") || d.code.starts_with("DT01")
}

/// The diagnostics of a host file, as [`super::report`] gives them for the
/// file in the session's mode; none for a bundled file.
#[salsa::tracked(returns(clone))]
pub fn file_diagnostics_query(db: &dyn Db, project: Project, file: SourceFile) -> Arc<Vec<Diagnostic>> {
    db.note_execution("file diagnostics");
    if matches!(file.origin(db), Origin::Bundled(_)) {
        return Arc::default();
    }
    let links = project_links(db, project);
    let st = stages(db, project, &links, file);
    let mut list = st.index;
    for u in &st.units {
        list.extend(u.bind.iter().cloned());
    }
    let starts: Vec<&Cycle> = links.cycles.iter().filter(|c| c.start.file == file).collect();
    if !starts.is_empty() {
        let notes = cycle_notes(db, project);
        for c in starts {
            let known = notes
                .iter()
                .any(|m| c.ids.iter().all(|id| m.contains(id.as_str())));
            if known {
                continue;
            }
            let report = ty::unit_bind_report(db, project, c.start);
            let deps = resolve::dependencies(db, c.start, &report.uses);
            if let Some((_, span)) = deps.into_iter().find(|(u, _)| *u == c.next) {
                list.push(Diagnostic::error(
                    index::code::DEPENDENCY_CYCLE,
                    span,
                    format!("circular dependency: {}", c.ids.join(" -> ")),
                ));
            }
        }
    }
    sort(&mut list);
    for u in &st.units {
        list.extend(u.types.iter().cloned());
    }
    sort(&mut list);
    // Lexical and syntax errors of files sharing the path drop expression
    // diagnostics too, as in the report, which compares paths.
    let path = file.path(db);
    let mut others: Vec<Diagnostic> = Vec::new();
    for &f in links.same_path.get(&path).into_iter().flatten() {
        if f != file {
            let st = stages(db, project, &links, f);
            others.extend(st.index.into_iter().filter(syntax));
            for u in &st.units {
                others.extend(u.bind.iter().chain(&u.types).filter(|d| syntax(d)).cloned());
            }
        }
    }
    for u in &st.units {
        for (d, droppable) in &u.exprs {
            let covered = |x: &Diagnostic| {
                syntax(x)
                    && x.span.range.start >= d.span.range.start
                    && x.span.range.end <= d.span.range.end
            };
            if *droppable && (list.iter().any(covered) || others.iter().any(covered)) {
                continue;
            }
            list.push(d.clone());
        }
    }
    sort(&mut list);
    for u in &st.units {
        list.extend(u.eval.iter().cloned());
    }
    sort(&mut list);
    let mut pathed: Vec<(Arc<str>, Diagnostic)> =
        list.into_iter().map(|d| (path.clone(), d)).collect();
    crate::base::strict::apply(&mut pathed, project.strict(db));
    Arc::new(pathed.into_iter().map(|(_, d)| d).collect())
}
