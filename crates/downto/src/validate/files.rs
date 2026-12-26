//! The diagnostics of one file, equal to those [`super::report`] gives with
//! its span in that file, assembled from memoised parts so that an edit
//! costs in proportion to what it invalidates rather than to the size of
//! the project.
//!
//! [`super::report`] walks every unit of the project and formats every
//! declaration. Here each unit's diagnostics are a query of their own,
//! [`unit_diagnostics_query`], and each file's a query over its units,
//! [`file_diagnostics_query`]. A file's query reads the units of other
//! files only along the dependencies of its own units, except for a file
//! with a unit on a circular dependency or concerning STD.STANDARD, which
//! the index and resolution report once per project. [`file_links_query`]
//! gives, free of byte offsets, the groups of units a file uses, along
//! which an edit of one file can change the diagnostics of another.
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
        bind: bind
            .lowering
            .iter()
            .chain(&bind.resolution)
            .cloned()
            .collect(),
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
        issues.extend(eval::statement_issues(db, project, arena).iter().cloned());
        issues.extend(eval::alias_issues(db, project, arena).iter().cloned());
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
                    eval::Loc::Region(_) | eval::Loc::Decl(_) => None,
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

/// Whether a unit `ast` of `file` lies in the graph of
/// `resolve::report_with`: a primary unit of a host file with a name.
fn in_graph(db: &dyn Db, unit: UnitSource) -> bool {
    !matches!(unit.file.origin(db), Origin::Bundled(_))
        && file_units(db, unit.file)
            .get(unit.ast)
            .is_some_and(|s| resolve::is_primary(s.kind))
        && resolve::unit_id(db, unit).is_some()
}

/// The circular dependencies that names the index does not see make among
/// the host's primary units, as `resolve::report_with` finds them, whether
/// or not some stage already reports them. Walks every unit; only a file
/// with a unit on such a cycle asks for it.
#[salsa::tracked(returns(clone))]
pub fn project_cycles(db: &dyn Db, project: Project) -> Arc<Vec<Cycle>> {
    db.note_execution("cycles");
    // The graph of `resolve::report_with`, sorted like its units.
    let mut graph = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        let path = file.path(db);
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = resolve::unit_id(db, unit) else {
                continue;
            };
            if resolve::is_primary(s.kind) {
                let key = (
                    id.library,
                    id.primary,
                    id.secondary,
                    path.clone(),
                    s.ordinal,
                );
                graph.push((key, unit));
            }
        }
    }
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
    let mut out = Vec::new();
    for cycle in resolve::shortest_cycles(&edges) {
        let start = cycle[0];
        let next = cycle.get(1).copied().unwrap_or(start);
        out.push(Cycle {
            start: graph[start].1,
            next: graph[next].1,
            ids: resolve::cycle_ids(db, &cycle, |i| graph[i].1),
        });
    }
    Arc::new(out)
}

/// The messages of the circular dependencies the index, lowering and
/// resolution report, context reference cycles included, which
/// [`super::report`] does not report again.
#[salsa::tracked(returns(clone))]
pub fn cycle_notes(db: &dyn Db, project: Project) -> Arc<Vec<String>> {
    db.note_execution("cycle notes");
    let mut out: Vec<String> = index::structure(db, project)
        .issues
        .iter()
        .filter(|i| {
            matches!(
                i.code,
                index::code::DEPENDENCY_CYCLE | index::code::CONTEXT_CYCLE
            )
        })
        .map(|i| i.message.clone())
        .collect();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            if resolve::unit_id(db, unit).is_some() {
                out.extend(
                    unit_cycle_notes_query(db, project, file, s.ast)
                        .iter()
                        .cloned(),
                );
            }
        }
    }
    Arc::new(out)
}

/// The host files sharing a path with another, by path. Reads paths alone,
/// which edits leave unchanged.
#[salsa::tracked(returns(clone))]
pub fn shared_paths(db: &dyn Db, project: Project) -> Arc<FastMap<Arc<str>, Vec<SourceFile>>> {
    db.note_execution("shared paths");
    let mut by_path: FastMap<Arc<str>, Vec<SourceFile>> = FastMap::default();
    for &file in project.files(db).iter() {
        if !matches!(file.origin(db), Origin::Bundled(_)) {
            by_path.entry(file.path(db)).or_default().push(file);
        }
    }
    Arc::new(by_path.into_iter().filter(|(_, f)| f.len() > 1).collect())
}

/// Whether some unit of `starts` reaches itself again over `next`. Walks
/// only what the units reach.
fn on_cycle(starts: &[UnitSource], next: impl Fn(UnitSource) -> Vec<UnitSource>) -> bool {
    for &start in starts {
        let mut seen: std::collections::HashSet<UnitSource> = std::collections::HashSet::new();
        let mut queue = next(start);
        while let Some(u) = queue.pop() {
            if u == start {
                return true;
            }
            if seen.insert(u) {
                queue.extend(next(u));
            }
        }
    }
    false
}

/// The units of the index's dependencies of a unit: its context, the
/// entity of an architecture and the like, and STD.STANDARD.
fn index_deps(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<UnitSource> {
    let context = index::context_of(db, project, unit);
    context
        .deps
        .iter()
        .chain(&context.implicit)
        .filter_map(|d| match d {
            index::Dep::Unit(_, source, _) => Some(*source),
            index::Dep::External(..) => None,
        })
        .collect()
}

/// The issues of the index located in a host file, as [`index::report`]
/// raises them. Those of the context of each unit and the duplicates of its
/// library are found from the file alone; when a unit of the file is on a
/// cycle of the index or concerns STD.STANDARD, which the index reports
/// once per project, they are taken from [`index::structure`].
fn index_issues(db: &dyn Db, project: Project, file: SourceFile) -> Vec<Issue> {
    let library = file.library(db);
    let stubs = file_units(db, file);
    let units: Vec<UnitSource> = stubs
        .units()
        .iter()
        .map(|s| UnitSource { file, ast: s.ast })
        .collect();
    let mut issues = Vec::new();
    let mut project_wide =
        library.as_str() == "std" && stubs.units().iter().any(|s| s.name.as_str() == "standard");
    for &unit in &units {
        let context = index::context_of(db, project, unit);
        issues.extend(context.issues.iter().cloned());
        project_wide |= context.standard_missing || context.standard_kind.is_some();
    }
    project_wide = project_wide
        || units
            .iter()
            .any(|&u| index_deps(db, project, u).contains(&u))
        || on_cycle(&units, |u| index_deps(db, project, u));
    if project_wide {
        return index::structure(db, project)
            .issues
            .iter()
            .filter(|i| i.site.unit.file == file)
            .cloned()
            .collect();
    }
    issues.extend(
        index::library_units(db, project, library)
            .issues
            .iter()
            .filter(|i| i.site.unit.file == file)
            .cloned(),
    );
    issues
}

/// The circular dependencies reported in a host file that names the index
/// does not see make. Only when a primary unit of the file lies on such a
/// cycle are the project's cycles found.
fn cycle_diagnostics(db: &dyn Db, project: Project, file: SourceFile) -> Vec<Diagnostic> {
    let members: Vec<UnitSource> = file_units(db, file)
        .units()
        .iter()
        .map(|s| UnitSource { file, ast: s.ast })
        .filter(|&u| in_graph(db, u))
        .collect();
    let next = |u: UnitSource| -> Vec<UnitSource> {
        unit_links_query(db, project, u.file, u.ast)
            .iter()
            .copied()
            .filter(|&v| in_graph(db, v))
            .collect()
    };
    if !on_cycle(&members, next) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let cycles = project_cycles(db, project);
    for c in cycles.iter().filter(|c| c.start.file == file) {
        let notes = cycle_notes(db, project);
        let known = notes
            .iter()
            .any(|m| c.ids.iter().all(|id| m.contains(id.as_str())));
        if known {
            continue;
        }
        let report = ty::unit_bind_report(db, project, c.start);
        let deps = resolve::dependencies(db, c.start, &report.uses);
        if let Some((_, span)) = deps.into_iter().find(|(u, _)| *u == c.next) {
            out.push(Diagnostic::error(
                index::code::DEPENDENCY_CYCLE,
                span,
                format!("circular dependency: {}", c.ids.join(" -> ")),
            ));
        }
    }
    out
}

/// The units of one file and the groups they use, free of byte offsets: the
/// edges along which an edit of one file can change the diagnostics of
/// another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileLinks {
    /// Each unit of the file by kind and name.
    pub units: Vec<(index::UnitKind, Name, Option<Name>)>,
    /// The groups of the file's units, as `(library, primary unit name)`; a
    /// secondary unit belongs to its primary unit's group.
    pub groups: Vec<Group>,
    /// The groups whose units the file's units use: through their context,
    /// as the entity of an architecture and the like, or by name. Sorted,
    /// without the file's own groups. The target of a configuration or an
    /// instantiation and the entity of a bound architecture are among the
    /// index's dependencies, so they need no entry of their own.
    pub uses: Vec<Group>,
}

fn group_of_stub(library: &Name, stub: &index::UnitStub) -> Group {
    let primary = match stub.kind {
        index::UnitKind::Architecture => stub
            .target
            .as_ref()
            .map_or(stub.name.clone(), |t| t.name.clone()),
        _ => stub.name.clone(),
    };
    (library.clone(), primary)
}

/// The [`FileLinks`] of a host file.
#[salsa::tracked(returns(clone))]
pub fn file_links_query(db: &dyn Db, project: Project, file: SourceFile) -> Arc<FileLinks> {
    db.note_execution("file links");
    let library = file.library(db);
    let mut out = FileLinks::default();
    let group = |id: &index::UnitId| (id.library.clone(), id.primary.clone());
    for s in file_units(db, file).units().iter() {
        let unit = UnitSource { file, ast: s.ast };
        out.units.push((
            s.kind,
            s.name.clone(),
            s.target.as_ref().map(|t| t.name.clone()),
        ));
        out.groups.push(group_of_stub(&library, s));
        let context = index::context_of(db, project, unit);
        for d in context.deps.iter().chain(&context.implicit) {
            if let index::Dep::Unit(id, _, _) = d {
                out.uses.push(group(id));
            }
        }
        for &v in unit_links_query(db, project, file, s.ast).iter() {
            if let Some(stub) = file_units(db, v.file).get(v.ast) {
                out.uses.push(group_of_stub(&v.file.library(db), stub));
            }
        }
    }
    out.groups.sort();
    out.groups.dedup();
    out.uses.sort();
    out.uses.dedup();
    out.uses.retain(|g| out.groups.binary_search(g).is_err());
    Arc::new(out)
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

fn stages(db: &dyn Db, project: Project, file: SourceFile) -> Stages {
    let mut index: Vec<Diagnostic> = parse(db, file)
        .diagnostics
        .iter()
        .map(Diagnostic::from)
        .collect();
    for issue in index_issues(db, project, file) {
        index.push(index::issue_diagnostic(db, &issue).1);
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
/// file in the session's mode; none for a bundled file. Nothing here walks
/// the units of other files, but for a file with a unit on a circular
/// dependency or concerning STD.STANDARD.
#[salsa::tracked(returns(clone))]
pub fn file_diagnostics_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
) -> Arc<Vec<Diagnostic>> {
    db.note_execution("file diagnostics");
    if matches!(file.origin(db), Origin::Bundled(_)) {
        return Arc::default();
    }
    let st = stages(db, project, file);
    let mut list = st.index;
    for u in &st.units {
        list.extend(u.bind.iter().cloned());
    }
    list.extend(cycle_diagnostics(db, project, file));
    sort(&mut list);
    for u in &st.units {
        list.extend(u.types.iter().cloned());
    }
    sort(&mut list);
    // Lexical and syntax errors of files sharing the path drop expression
    // diagnostics too, as in the report, which compares paths.
    let path = file.path(db);
    let mut others: Vec<Diagnostic> = Vec::new();
    for &f in shared_paths(db, project).get(&path).into_iter().flatten() {
        if f != file {
            let st = stages(db, project, f);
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
