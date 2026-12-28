//! The project-wide resolution result: every name use with its byte range
//! and a stable textual description, and all diagnostics.
use super::cycles::components;
use super::data::{all_bodies, items, unit_id, unit_kind};
use super::table::{RegionSeg, Table, split, table};
use super::visible::{decl_kind, decl_of};
use super::walk::{resolve_body_query, resolve_unit_query};
use super::{Arena, DeclKey, Def, Defer, Issue, Res, Resolved, ScopeId, Site};
use crate::Kind;
use crate::base::{Diagnostic, FastMap, FileId, Name, Span};
use crate::db::{Db, Origin, Project, SourceFile, parse};
use crate::hir::{
    self, BodyId, DeclId, DeclKind, EntryKind, ItemTree, ListKind, NodeKey, Owner, RegionId,
    SourceMap, Src,
};
use crate::index::{self, AstPtr, UnitId, UnitKind, UnitSource, ast_id_map, file_units};
use crate::syntax::{SyntaxElement, SyntaxKind as K, SyntaxNode, SyntaxToken};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;

/// The class of a name use, for summaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    /// One declaration, library or design unit.
    Declaration,
    Overloaded,
    Deferred,
    Formal,
    Label,
    PredefinedAttribute,
    Unresolved,
}

/// One name use with its range and its resolution in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedUse {
    pub range: Range<usize>,
    pub name: Name,
    pub res: Res,
    pub category: Category,
    /// `lib.unit.path.name@kind`, `overloaded(n)`, `deferred(field)`,
    /// `formal ...`, `predefined-attribute` or `unresolved`.
    pub text: String,
    /// The candidates of an overloaded use, described and sorted.
    pub candidates: Vec<String>,
    /// The declaration's defining name, for navigation, when the use
    /// denotes one declaration or design unit.
    pub target: Option<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindUnit {
    pub id: UnitId,
    pub file: FileId,
    pub path: Arc<str>,
    pub origin: Origin,
    /// Sorted by range.
    pub uses: Vec<ResolvedUse>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BindReport {
    /// Sorted like the HIR report: library, primary name, primary units
    /// first, architecture name, path and position.
    pub units: Vec<BindUnit>,
    /// Lexical, syntax, index, lowering and resolution diagnostics, sorted
    /// by path, position and code.
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
    /// The resolution diagnostics alone, sorted the same way.
    pub resolution: Vec<(Arc<str>, Diagnostic)>,
    /// Lowering and resolution diagnostics inside bundled units, when they
    /// were resolved. They stay out of the host's listing.
    pub bundled: Vec<(Arc<str>, Diagnostic)>,
}

fn sort(list: &mut Vec<(Arc<str>, Diagnostic)>) {
    list.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    list.dedup();
}

/// Resolve every unit of the host's files, and with `bundled` also the
/// units of bundled standard library files.
pub fn report(db: &dyn Db, project: Project, bundled: bool) -> BindReport {
    report_with(db, project, bundled, &|u| {
        unit_report_query(db, project, u.file, u.ast)
    })
}

/// The resolution of one arena, as name resolution gives it.
pub fn resolved(db: &dyn Db, project: Project, arena: Arena) -> Arc<Resolved> {
    match arena {
        Arena::Unit(u) => resolve_unit_query(db, project, u.file, u.ast),
        Arena::Body(b) => {
            let (f, a, k) = split(b);
            resolve_body_query(db, project, f, a, k)
        }
    }
}

/// [`report`] with the report of each unit taken from `units`, such as
/// resolution narrowed by profile.
pub fn report_with(
    db: &dyn Db,
    project: Project,
    bundled: bool,
    units: &dyn Fn(UnitSource) -> Arc<UnitReport>,
) -> BindReport {
    let mut out = BindReport::default();
    let index = index::report(db, project, index::Listing::Host);
    out.diagnostics.extend(index.diagnostics.iter().cloned());
    for unit in super::cycles::named_first(db, project) {
        let _ = resolved(db, project, Arena::Unit(unit));
    }
    let mut keyed = Vec::new();
    let mut graph = Vec::new();
    for &file in project.files(db).iter() {
        let path = file.path(db);
        let is_bundled = matches!(file.origin(db), Origin::Bundled(_));
        if is_bundled && !bundled {
            continue;
        }
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = unit_id(db, unit) else {
                continue;
            };
            let rank = match s.kind {
                UnitKind::Architecture => 1,
                UnitKind::PackageBody => 2,
                _ => 0,
            };
            let key = (
                id.library.clone(),
                id.primary.clone(),
                rank,
                id.secondary.clone(),
                path.clone(),
                s.ordinal,
            );
            let one = units(unit);
            if is_bundled {
                for d in one.lowering.iter().chain(&one.resolution).cloned() {
                    out.bundled.push((path.clone(), d));
                }
            } else {
                for d in one.lowering.iter().cloned() {
                    out.diagnostics.push((path.clone(), d));
                }
                for d in one.resolution.iter().cloned() {
                    out.resolution.push((path.clone(), d.clone()));
                    out.diagnostics.push((path.clone(), d));
                }
            }
            if !is_bundled && is_primary(s.kind) {
                graph.push((
                    key.clone(),
                    unit,
                    path.clone(),
                    dependencies(db, unit, &one.uses),
                ));
            }
            let uses = one.uses.clone();
            keyed.push((
                key,
                BindUnit {
                    id,
                    file: file.id(db),
                    path: path.clone(),
                    origin: file.origin(db),
                    uses,
                },
            ));
        }
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    out.units = keyed.into_iter().map(|(_, u)| u).collect();
    graph.sort_by(|a, b| a.0.cmp(&b.0));
    for (path, d) in dependency_cycles(db, &graph, &out.diagnostics) {
        out.resolution.push((path.clone(), d.clone()));
        out.diagnostics.push((path, d));
    }
    sort(&mut out.diagnostics);
    sort(&mut out.resolution);
    sort(&mut out.bundled);
    out
}

pub fn is_primary(kind: UnitKind) -> bool {
    !matches!(kind, UnitKind::Architecture | UnitKind::PackageBody)
}

/// The units other than `unit` that its name uses denote or select from,
/// each with the range of its first use.
pub fn used_units(unit: UnitSource, uses: &[ResolvedUse]) -> Vec<(UnitSource, Range<usize>)> {
    let mut out: Vec<(UnitSource, Range<usize>)> = Vec::new();
    let mut add = |u: UnitSource, range: &Range<usize>| {
        if u != unit && !out.iter().any(|(x, _)| *x == u) {
            out.push((u, range.clone()));
        }
    };
    let mut def_units = |def: &Def, range: &Range<usize>| match def {
        Def::Unit(u) => add(*u, range),
        Def::Decl(k) | Def::Implicit(k) | Def::Alternative(k, _) => {
            add(k.arena.unit(), range);
            let mut instance = k.instance.clone();
            while let Some(i) = instance {
                instance = match &i.container {
                    super::Container::Unit(u) => {
                        add(*u, range);
                        None
                    }
                    super::Container::Decl(c) => {
                        add(c.arena.unit(), range);
                        c.instance.clone()
                    }
                };
            }
        }
        Def::Library(_) => {}
    };
    for u in uses {
        match &u.res {
            Res::Def(d) | Res::Formal(Some(d)) => def_units(d, &u.range),
            Res::Overloaded(ds) => {
                for d in ds.iter() {
                    def_units(d, &u.range);
                }
            }
            _ => {}
        }
    }
    out
}

/// The primary units other than `unit` that its name uses denote or
/// select from, each with the first use.
pub fn dependencies(
    db: &dyn Db,
    unit: UnitSource,
    uses: &[ResolvedUse],
) -> Vec<(UnitSource, Span)> {
    used_units(unit, uses)
        .into_iter()
        .filter(|(u, _)| unit_kind(db, *u).is_some_and(is_primary))
        .map(|(u, range)| (u, span(db, unit, range)))
        .collect()
}

type Node = (
    (Name, Name, i32, Option<Name>, Arc<str>, u32),
    UnitSource,
    Arc<str>,
    Vec<(UnitSource, Span)>,
);

/// Circular dependencies among primary units through names that the index
/// does not see (LRM 13.5): one diagnostic per cycle, at the first unit's
/// use of the next, unless the index reported the cycle, as a dependency
/// cycle or a context reference cycle.
fn dependency_cycles(
    db: &dyn Db,
    graph: &[Node],
    reported: &[(Arc<str>, Diagnostic)],
) -> Vec<(Arc<str>, Diagnostic)> {
    let at: FastMap<UnitSource, usize> = graph.iter().enumerate().map(|(i, n)| (n.1, i)).collect();
    let edges: Vec<Vec<(usize, Span)>> = graph
        .iter()
        .map(|n| {
            let mut e: Vec<(usize, Span)> =
                n.3.iter()
                    .filter_map(|(u, s)| Some((*at.get(u)?, s.clone())))
                    .collect();
            e.sort_by_key(|(j, _)| *j);
            e
        })
        .collect();
    let targets: Vec<Vec<usize>> = edges
        .iter()
        .map(|e| e.iter().map(|(j, _)| *j).collect())
        .collect();
    let mut out = Vec::new();
    for cycle in shortest_cycles(&targets) {
        let start = cycle[0];
        let ids = cycle_ids(db, &cycle, |i| graph[i].1);
        let known = reported.iter().any(|(_, d)| {
            matches!(
                d.code,
                index::code::DEPENDENCY_CYCLE | index::code::CONTEXT_CYCLE
            ) && ids.iter().all(|id| d.message.contains(id.as_str()))
        });
        if known {
            continue;
        }
        let next = cycle.get(1).copied().unwrap_or(start);
        let Some((_, span)) = edges[start].iter().find(|(j, _)| *j == next) else {
            continue;
        };
        out.push((
            graph[start].2.clone(),
            Diagnostic::error(
                index::code::DEPENDENCY_CYCLE,
                span.clone(),
                format!("circular dependency: {}", ids.join(" -> ")),
            ),
        ));
    }
    out
}

/// The names of the units of a cycle of [`shortest_cycles`], its first
/// unit repeated at the end.
pub fn cycle_ids(db: &dyn Db, cycle: &[usize], unit: impl Fn(usize) -> UnitSource) -> Vec<String> {
    cycle
        .iter()
        .chain(cycle.first())
        .map(|&i| unit_id(db, unit(i)).map_or_else(|| "?".to_owned(), |id| id.to_string()))
        .collect()
}

/// The cycles of a graph whose edges are sorted by target: from each node
/// in turn that lies on no cycle found yet, the shortest path back to
/// itself over such nodes, by breadth. Each cycle begins at that node.
pub fn shortest_cycles(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut done = vec![false; edges.len()];
    // A path back to a node stays in its strongly connected component, so the
    // nodes on no cycle, most of them, need no search.
    let mut component = vec![0; edges.len()];
    for (c, nodes) in components(edges).into_iter().enumerate() {
        for n in nodes {
            component[n] = c;
        }
    }
    for start in 0..edges.len() {
        if done[start] {
            continue;
        }
        let mut prev: FastMap<usize, usize> = FastMap::default();
        let mut queue = std::collections::VecDeque::from([start]);
        let mut back = None;
        while let Some(i) = queue.pop_front() {
            for &j in &edges[i] {
                if j == start {
                    back = Some(i);
                    break;
                }
                if component[j] == component[start] && !done[j] && !prev.contains_key(&j) {
                    prev.insert(j, i);
                    queue.push_back(j);
                }
            }
            if back.is_some() {
                break;
            }
        }
        let Some(mut last) = back else { continue };
        let mut cycle = vec![last];
        while let Some(&p) = prev.get(&last) {
            cycle.push(p);
            last = p;
        }
        if *cycle.last().unwrap_or(&start) != start {
            cycle.push(start);
        }
        cycle.reverse();
        for &i in &cycle {
            done[i] = true;
        }
        out.push(cycle);
    }
    out
}

/// The resolution of one design unit and all of its bodies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnitReport {
    /// Sorted by range.
    pub uses: Vec<ResolvedUse>,
    /// Lowering problems of the unit and its bodies.
    pub lowering: Vec<Diagnostic>,
    pub resolution: Vec<Diagnostic>,
}

/// Resolve one design unit and its bodies.
pub fn unit_report(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<UnitReport> {
    unit_report_query(db, project, unit.file, unit.ast)
}

/// The report of one unit, kept so that analysing again without an edit
/// only collects the reports of the units.
#[salsa::tracked(returns(clone))]
pub fn unit_report_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: index::FileAstId,
) -> Arc<UnitReport> {
    db.note_execution("unit report");
    let unit = UnitSource { file, ast };
    Arc::new(unit_report_with(db, project, unit, &|a| {
        resolved(db, project, a)
    }))
}

/// [`unit_report`] with the resolution of each arena taken from `results`.
pub fn unit_report_with(
    db: &dyn Db,
    project: Project,
    unit: UnitSource,
    results: &dyn Fn(Arena) -> Arc<Resolved>,
) -> UnitReport {
    let file = unit.file;
    let mut out = UnitReport::default();
    let nodes = Nodes::default();
    let mut described = Described::default();
    let mut arenas: Vec<Arc<Resolved>> = vec![results(Arena::Unit(unit))];
    let (_, map) = hir::decl_exprs_with_source_map(db, unit);
    let mut problems = map.problems.clone();
    for b in all_bodies(db, unit) {
        arenas.push(results(Arena::Body(b)));
        let (_, m) = hir::body_with_source_map(db, b);
        problems.extend(m.problems.iter().cloned());
    }
    for p in problems {
        let span = Span {
            source: file.id(db),
            range: p.range,
        };
        out.lowering
            .push(Diagnostic::error(p.code, span, p.message));
    }
    for r in &arenas {
        for u in &r.uses {
            let range = locate(db, &nodes, &u.site).map(|s| s.range).unwrap_or(0..0);
            out.uses.push(resolved_use(
                db,
                &nodes,
                &mut described,
                range,
                &u.name,
                &u.res,
            ));
        }
        for issue in &r.issues {
            out.resolution
                .push(diagnostic(db, &nodes, file.id(db), issue));
        }
    }
    // Searched for in strict mode alone, which reports it (decision 0033).
    if project.strict(db) {
        for issue in super::instances::endless_instances(db, project, unit) {
            out.resolution
                .push(diagnostic(db, &nodes, file.id(db), &issue));
        }
    }
    out.uses.sort_by(|a, b| {
        (a.range.start, a.range.end, &a.name, &a.text).cmp(&(
            b.range.start,
            b.range.end,
            &b.name,
            &b.text,
        ))
    });
    out.uses.dedup();
    out
}

/// Descriptions of candidates already described, and sorted candidate
/// lists: an overload set used many times is described once.
#[derive(Default)]
struct Described {
    defs: FastMap<(Def, Name), String>,
    sets: FastMap<(Arc<[Def]>, Name), Vec<String>>,
    /// The defining name of each definition a use denotes.
    targets: FastMap<Def, Option<Span>>,
    /// Whether each definition a use denotes is a label.
    labels: FastMap<Def, bool>,
}

impl Described {
    fn describe(&mut self, db: &dyn Db, def: &Def, name: &Name) -> String {
        self.defs
            .entry((def.clone(), name.clone()))
            .or_insert_with(|| describe(db, def, name))
            .clone()
    }

    fn target(&mut self, db: &dyn Db, nodes: &Nodes, def: &Def) -> Option<Span> {
        if let Some(t) = self.targets.get(def) {
            return t.clone();
        }
        let t = def_span_in(db, nodes, def);
        self.targets.insert(def.clone(), t.clone());
        t
    }

    fn is_label(&mut self, db: &dyn Db, def: &Def) -> bool {
        if let Some(&l) = self.labels.get(def) {
            return l;
        }
        let l = matches!(def, Def::Alternative(..))
            || matches!(decl_kind(db, def), Some(DeclKind::Label(_)));
        self.labels.insert(def.clone(), l);
        l
    }

    fn candidates(&mut self, db: &dyn Db, defs: &Arc<[Def]>, name: &Name) -> Vec<String> {
        let key = (defs.clone(), name.clone());
        if let Some(list) = self.sets.get(&key) {
            return list.clone();
        }
        let mut list: Vec<String> = defs
            .iter()
            .map(|d| {
                self.defs
                    .entry((d.clone(), name.clone()))
                    .or_insert_with(|| describe(db, d, name))
                    .clone()
            })
            .collect();
        list.sort();
        self.sets.insert(key, list.clone());
        list
    }
}

fn resolved_use(
    db: &dyn Db,
    nodes: &Nodes,
    described: &mut Described,
    range: Range<usize>,
    name: &Name,
    res: &Res,
) -> ResolvedUse {
    let mut candidates = Vec::new();
    let mut target = None;
    let (category, text) = match res {
        Res::Def(def) => {
            target = described.target(db, nodes, def);
            let category = if described.is_label(db, def) {
                Category::Label
            } else {
                Category::Declaration
            };
            (category, described.describe(db, def, name))
        }
        Res::Overloaded(defs) => {
            candidates = described.candidates(db, defs, name);
            (Category::Overloaded, format!("overloaded({})", defs.len()))
        }
        Res::Deferred(d) => (
            Category::Deferred,
            match d {
                Defer::Field => "deferred(field)",
                Defer::Choice => "deferred(choice)",
                Defer::External => "deferred(external)",
            }
            .to_owned(),
        ),
        Res::Formal(None) => (Category::Formal, "formal".to_owned()),
        Res::Formal(Some(def)) => {
            target = described.target(db, nodes, def);
            (
                Category::Formal,
                format!("formal {}", described.describe(db, def, name)),
            )
        }
        Res::PredefinedAttribute => (
            Category::PredefinedAttribute,
            "predefined-attribute".to_owned(),
        ),
        Res::Unresolved => (Category::Unresolved, "unresolved".to_owned()),
    };
    ResolvedUse {
        range,
        name: name.clone(),
        res: res.clone(),
        category,
        text,
        candidates,
        target,
    }
}

fn diagnostic(db: &dyn Db, nodes: &Nodes, file: FileId, issue: &Issue) -> Diagnostic {
    let span = locate(db, nodes, &issue.site).unwrap_or(Span {
        source: file,
        range: 0..0,
    });
    let mut d = Diagnostic::error(issue.code, span, issue.message.clone());
    d.related = issue
        .related
        .iter()
        .filter_map(|(s, note)| Some((locate(db, nodes, s)?, note.clone())))
        .collect();
    d
}

/// The kind word of a definition in dumps.
pub fn kind_word(db: &dyn Db, def: &Def) -> &'static str {
    match def {
        Def::Library(_) => "library",
        Def::Implicit(_) => "implicit",
        Def::Alternative(..) => "alternative",
        Def::Unit(u) => match unit_kind(db, *u) {
            Some(UnitKind::Entity) => "entity",
            Some(UnitKind::Architecture) => "architecture",
            Some(UnitKind::Package) => "package",
            Some(UnitKind::PackageBody) => "package-body",
            Some(UnitKind::PackageInstance) => "package-instance",
            Some(UnitKind::Configuration) => "configuration",
            Some(UnitKind::Context) => "context",
            None => "unit",
        },
        Def::Decl(_) => match decl_kind(db, def) {
            Some(k) => decl_word(&k),
            None => "declaration",
        },
    }
}

fn decl_word(kind: &DeclKind) -> &'static str {
    match kind {
        DeclKind::Type(_) => "type",
        DeclKind::Subtype => "subtype",
        DeclKind::Constant { .. } => "constant",
        DeclKind::Signal(_) => "signal",
        DeclKind::Variable { .. } => "variable",
        DeclKind::File => "file",
        DeclKind::Alias { .. } => "alias",
        DeclKind::Attribute => "attribute",
        DeclKind::AttributeSpec { .. } => "attribute-specification",
        DeclKind::Component => "component",
        DeclKind::Subprogram { function: true, .. } => "function",
        DeclKind::Subprogram { .. } => "procedure",
        DeclKind::Package { .. } => "package",
        DeclKind::PackageBody => "package-body",
        DeclKind::PackageInstance => "package-instance",
        DeclKind::InterfaceObject { list, .. } => match list {
            ListKind::Generic => "generic",
            ListKind::Port => "port",
            ListKind::Parameter => "parameter",
        },
        DeclKind::InterfaceType => "generic-type",
        DeclKind::InterfaceSubprogram { .. } => "generic-subprogram",
        DeclKind::InterfacePackage { .. } => "generic-package",
        DeclKind::GroupTemplate { .. } => "group-template",
        DeclKind::Group => "group",
        DeclKind::Disconnection => "disconnection",
        DeclKind::ConfigurationSpec { .. } => "configuration-specification",
        DeclKind::Label(_) => "label",
        DeclKind::Guard => "guard",
        DeclKind::EnumLiteral => "literal",
        DeclKind::PhysicalUnit { .. } => "unit",
        DeclKind::Field => "field",
        DeclKind::GenerateParameter => "generate-parameter",
        DeclKind::LoopParameter => "loop-parameter",
    }
}

/// A design unit as `lib.name`, `lib.entity(arch)` or `lib.package(body)`.
fn unit_text(db: &dyn Db, u: UnitSource) -> String {
    match unit_id(db, u) {
        Some(id) => match (id.kind, &id.secondary) {
            (_, Some(a)) => format!("{}.{}({a})", id.library, id.primary),
            (UnitKind::PackageBody, None) => format!("{}.{}(body)", id.library, id.primary),
            _ => format!("{}.{}", id.library, id.primary),
        },
        None => "?".to_owned(),
    }
}

/// A stable description: `lib.unit.path.name@kind`, with `[n]` after a
/// name declared more than once in its region. An implicit operation
/// `name` of a type prints as `lib.unit.path.name(type)@implicit`.
pub fn describe(db: &dyn Db, def: &Def, name: &Name) -> String {
    match def {
        Def::Library(l) => format!("{l}@library"),
        Def::Unit(u) => format!("{}@{}", unit_text(db, *u), kind_word(db, def)),
        Def::Decl(k) => format!("{}@{}", key_text(db, k), kind_word(db, def)),
        Def::Alternative(k, l) => format!("{}.{l}@alternative", key_text(db, k)),
        Def::Implicit(k) => {
            let s = scope_text(db, k);
            let ty = key_text(db, k);
            let ty = ty.rsplit_once('.').map_or(ty.as_str(), |(_, t)| t);
            format!("{s}.{name}({ty})@implicit")
        }
    }
}

fn arena_text(db: &dyn Db, arena: Arena) -> String {
    match arena {
        Arena::Unit(u) | Arena::Body(BodyId::Concurrent(u)) => unit_text(db, u),
        Arena::Body(b @ BodyId::Process(u, ast)) => {
            let it = items(db, Arena::Unit(u));
            let mut s = unit_text(db, u);
            if let Some(r) = it.tree().region_of_ast(ast) {
                region_text(db, Arena::Unit(u), r, &mut s);
            } else {
                // An unlabelled process: its position among the processes.
                let scope = hir::body_scope(db, b);
                region_text(db, Arena::Unit(u), scope.region, &mut s);
                let k = hir::processes(db, u).iter().position(|a| *a == ast);
                s.push_str(&format!(".process#{}", k.map_or(0, |k| k + 1)));
            }
            s
        }
        Arena::Body(b @ BodyId::Subprogram(u, _)) => {
            let scope = hir::body_scope(db, b);
            let pa = scope.parent.map_or(Arena::Unit(u), Arena::Body);
            let t = table(db, pa);
            match scope.decl.and_then(|d| t.key(d).cloned()) {
                Some(k) => key_text(db, &k),
                None => arena_text(db, pa),
            }
        }
    }
}

/// Append the path of region `r` of an arena, from its root.
fn region_text(db: &dyn Db, arena: Arena, r: RegionId, out: &mut String) {
    let t = table(db, arena);
    let Some(path) = t.region_paths.get(r.0 as usize).cloned() else {
        return;
    };
    path_text(db, arena, &path, out);
}

fn path_text(db: &dyn Db, arena: Arena, path: &[RegionSeg], out: &mut String) {
    path_text_from(db, arena, path, 0, out);
}

/// Append the segments of `path` from index `from`.
fn path_text_from(db: &dyn Db, arena: Arena, path: &[RegionSeg], from: usize, out: &mut String) {
    let t = table(db, arena);
    let it = items(db, arena);
    let tree = it.tree();
    for (i, seg) in path.iter().enumerate().skip(from) {
        out.push('.');
        match seg {
            RegionSeg::Decl(n, which) => {
                out.push_str(n.as_str());
                if count(&t, &path[..i], n) > 1 {
                    let d = t.find_at(&path[..i], n, which);
                    let ordinal = d.map_or(which.nth, |d| t.ordinals[d.0 as usize]);
                    out.push_str(&format!("[{}]", ordinal + 1));
                }
            }
            RegionSeg::Ast(ast) => ast_text(tree, *ast, out),
            RegionSeg::Loop(stmt) => {
                let label = tree
                    .decls
                    .iter()
                    .find(|d| {
                        matches!(d.kind, DeclKind::Label(_))
                            && d.src == Src::Stmt(crate::hir::StmtId(*stmt))
                    })
                    .and_then(|d| d.name.clone());
                match label {
                    Some(l) => out.push_str(l.as_str()),
                    None => out.push_str("loop"),
                }
            }
            RegionSeg::Anonymous(_) => out.push('?'),
        }
    }
}

/// A statement or configuration region: its label, or its kind and
/// position among its kind's siblings. Never an id.
fn ast_text(tree: &ItemTree, ast: index::FileAstId, out: &mut String) {
    let label = tree
        .decls_of_ast(ast)
        .find(|&d| matches!(tree.decl(d).kind, DeclKind::Label(_)))
        .and_then(|d| tree.decl(d).name.clone());
    if let Some(l) = label {
        out.push_str(l.as_str());
        return;
    }
    let Some(r) = tree.region_of_ast(ast) else {
        out.push('?');
        return;
    };
    let owner = &tree.region(r).owner;
    if let (Owner::Alternative { .. }, Some(a)) = (owner, tree.alternative(r)) {
        // The alternative's generate statement comes first.
        if let Some(l) = &a.label {
            out.push_str(l.as_str());
            out.push('.');
        }
        if let Owner::Alternative { label: None, .. } = owner {
            out.push_str(&format!("alternative#{}", a.position + 1));
            return;
        }
    }
    match owner {
        Owner::Alternative { label: Some(l), .. } => return out.push_str(l.as_str()),
        Owner::BlockConfiguration { name: Some(n), .. } => {
            return out.push_str(&format!("for({n})"));
        }
        _ => {}
    }
    let word = match owner {
        Owner::Process { .. } => "process",
        Owner::Alternative { .. } => "alternative",
        Owner::ComponentConfiguration { .. } | Owner::BlockConfiguration { .. } => "for",
        _ => "block",
    };
    let n = tree.region(r).parent.map_or(0, |p| {
        tree.children(p)
            .filter(|&c| {
                std::mem::discriminant(&tree.region(c).owner) == std::mem::discriminant(owner)
            })
            .position(|c| c == r)
            .unwrap_or(0)
    });
    out.push_str(&format!("{word}#{}", n + 1));
}

/// The declarations of `name` in a region, without attribute
/// specifications and bodies, which declare nothing.
fn count(t: &Table, region: &[RegionSeg], name: &Name) -> usize {
    t.homograph_count(region, name)
}

/// The region a declaration belongs to: its arena and region path, or the
/// instance it is seen through and its path within the instance.
fn scope_text(db: &dyn Db, k: &DeclKey) -> String {
    match &k.instance {
        Some(i) => {
            let mut s = match &i.container {
                super::Container::Unit(u) => unit_text(db, *u),
                super::Container::Decl(c) => key_text(db, c),
            };
            path_text_from(db, k.arena, &k.region, i.depth as usize, &mut s);
            s
        }
        None => {
            let mut s = arena_text(db, k.arena);
            path_text(db, k.arena, &k.region, &mut s);
            s
        }
    }
}

fn key_text(db: &dyn Db, k: &DeclKey) -> String {
    let mut s = scope_text(db, k);
    s.push('.');
    s.push_str(k.name.as_str());
    let t = table(db, k.arena);
    if count(&t, &k.region, &k.name) > 1 {
        let ordinal = t.find(k).map_or(k.which.nth, |d| t.ordinals[d.0 as usize]);
        s.push_str(&format!("[{}]", ordinal + 1));
    }
    s
}

// Spans.

type NodeList = Arc<Vec<SyntaxNode>>;

/// The expression and statement nodes of units, indexed once per unit so
/// that locating many uses in deep expressions stays linear, and what
/// locating many clauses and names of one node needs of it.
#[derive(Default)]
pub(crate) struct Nodes(
    RefCell<FastMap<(FileId, index::FileAstId), UnitNodes>>,
    /// The use clause nodes of each region.
    RefCell<FastMap<ScopeId, NodeList>>,
    /// The defining names of each declaration node.
    RefCell<FastMap<(FileId, NodeKey), NodeList>>,
    /// The range of each statement label a region declares.
    RefCell<FastMap<ScopeId, Labels>>,
    /// The first token of each item of the list of a declaration node.
    RefCell<FastMap<(FileId, NodeKey), Items>>,
);

type Labels = Arc<FastMap<DeclId, Range<usize>>>;
type Items = Arc<Vec<Option<Range<usize>>>>;

impl Nodes {
    /// The [`defining_names`] of a declaration node of `unit`, collected
    /// once: a type may declare many literals.
    fn defining_names(&self, db: &dyn Db, unit: UnitSource, node: &SyntaxNode) -> NodeList {
        let range = node.text_range();
        let key = (unit.file.id(db), (range.start, range.end, node.kind()));
        if let Some(names) = self.2.borrow().get(&key) {
            return names.clone();
        }
        let names = Arc::new(defining_names(node));
        db.note_steps("defining name", names.len());
        self.2.borrow_mut().insert(key, names.clone());
        names
    }

    /// The labels of the statements directly in the region `scope`, collected
    /// once: a configuration specification can name each of many.
    fn labels(&self, db: &dyn Db, scope: ScopeId) -> Labels {
        if let Some(labels) = self.3.borrow().get(&scope) {
            return labels.clone();
        }
        let labels = Arc::new(region_labels(db, scope));
        self.3.borrow_mut().insert(scope, labels.clone());
        labels
    }

    /// The range of entity designator or instantiation list label `index`
    /// below `node`, a node of `unit`, whose list is read once.
    fn item(
        &self,
        db: &dyn Db,
        unit: UnitSource,
        node: &SyntaxNode,
        index: u32,
    ) -> Option<Range<usize>> {
        let range = node.text_range();
        let key = (unit.file.id(db), (range.start, range.end, node.kind()));
        let known = self.4.borrow().get(&key).cloned();
        let items = known.unwrap_or_else(|| {
            let items = Arc::new(item_ranges(node));
            db.note_steps("listed item", items.len());
            self.4.borrow_mut().insert(key, items.clone());
            items
        });
        items.get(index as usize)?.clone()
    }
}

/// The nodes of one unit's syntax tree by range and kind. The index walks
/// the green tree once; a node becomes a positioned [`SyntaxNode`] only
/// when a use asks for it, together with the ancestors it hangs from, which
/// later requests share.
pub(crate) struct UnitNodes {
    root: Option<SyntaxNode>,
    /// Per node in preorder: its parent's index, its index among the
    /// parent's children and its start.
    nodes: Vec<(u32, u32, usize)>,
    /// The last node in preorder with each range and kind.
    by_key: FastMap<NodeKey, u32>,
    made: RefCell<Vec<Option<SyntaxNode>>>,
}

impl UnitNodes {
    fn new(root: Option<SyntaxNode>) -> Self {
        let mut nodes = Vec::new();
        let mut by_key = FastMap::default();
        if let Some(root) = &root {
            let start = root.text_range().start;
            // (green node, its index, its start, next child to visit, offset of that child)
            let mut stack: Vec<(&crate::syntax::GreenNode, u32, usize, usize)> = Vec::new();
            let green = root.green();
            by_key.insert((start, start + green.text_len(), green.kind()), 0);
            nodes.push((0, 0, start));
            stack.push((green, 0, 0, start));
            while let Some(top) = stack.last_mut() {
                let (node, me, next, offset) = *top;
                let Some(child) = node.children().get(next) else {
                    stack.pop();
                    continue;
                };
                top.2 += 1;
                top.3 += child.text_len();
                if let crate::syntax::GreenElement::Node(g) = child {
                    let index = nodes.len() as u32;
                    nodes.push((me, next as u32, offset));
                    by_key.insert((offset, offset + g.text_len(), g.kind()), index);
                    stack.push((g, index, 0, offset));
                }
            }
        }
        let made = RefCell::new(vec![None; nodes.len()]);
        Self {
            root,
            nodes,
            by_key,
            made,
        }
    }

    /// The node with index `i`, made from its nearest made ancestor down.
    /// Iterative: operator chains nest deeply.
    fn node(&self, i: u32) -> Option<SyntaxNode> {
        let mut made = self.made.borrow_mut();
        let mut path = Vec::new();
        let mut cur = i;
        let mut node = loop {
            if let Some(n) = made.get(cur as usize)?.clone() {
                break n;
            }
            if cur == 0 {
                let root = self.root.clone()?;
                made[0] = Some(root.clone());
                break root;
            }
            path.push(cur);
            cur = self.nodes.get(cur as usize)?.0;
        };
        while let Some(j) = path.pop() {
            let (_, child, start) = self.nodes[j as usize];
            let crate::syntax::GreenElement::Node(green) =
                node.green().children().get(child as usize)?
            else {
                return None;
            };
            let range = start..start + green.text_len();
            let same = |n: &SyntaxNode| Arc::ptr_eq(n.green(), green) && n.text_range() == range;
            // The child containing the range, unless an empty sibling
            // before it contains it too.
            let next = match node.child_containing(&range).filter(same) {
                Some(n) => n,
                None => node.children().find(same)?,
            };
            made[j as usize] = Some(next.clone());
            node = next;
        }
        Some(node)
    }
}

fn node_at(db: &dyn Db, nodes: &Nodes, unit: UnitSource, key: NodeKey) -> Option<SyntaxNode> {
    let found = {
        let mut cache = nodes.0.borrow_mut();
        let index = cache
            .entry((unit.file.id(db), unit.ast))
            .or_insert_with(|| UnitNodes::new(ast_node(db, unit, unit.ast)));
        index.by_key.get(&key).and_then(|&i| index.node(i))
    };
    if found.is_some() {
        return found;
    }
    let tree = &parse(db, unit.file).tree;
    AstPtr {
        kind: key.2,
        range: key.0..key.1,
    }
    .to_node(tree)
}

fn ast_node(db: &dyn Db, unit: UnitSource, ast: index::FileAstId) -> Option<SyntaxNode> {
    let tree = &parse(db, unit.file).tree;
    ast_id_map(db, unit.file).ptr(ast)?.to_node(tree)
}

fn map_of(db: &dyn Db, arena: Arena) -> Arc<SourceMap> {
    match arena {
        Arena::Unit(u) => hir::decl_exprs_with_source_map(db, u).1,
        Arena::Body(b) => hir::body_with_source_map(db, b).1,
    }
}

fn significant(node: &SyntaxNode) -> Vec<SyntaxToken> {
    node.significant_tokens()
        .filter(|t| !t.is_missing())
        .collect()
}

fn is_designator(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Identifier
            | Kind::ExtendedIdentifier
            | Kind::CharacterLiteral
            | Kind::StringLiteral
            | Kind::All
    )
}

/// The token after the first `after` token among a node's own tokens.
fn token_after(node: &SyntaxNode, after: Kind) -> Option<SyntaxToken> {
    let mut seen = false;
    for t in node.child_tokens() {
        if t.kind() == after {
            seen = true;
        } else if seen && !t.kind().is_trivia() && !t.is_missing() {
            return Some(t);
        }
    }
    None
}

/// The designator token of a name expression node.
fn designator_token(node: &SyntaxNode) -> Option<SyntaxToken> {
    match node.kind() {
        K::SelectedName => token_after(node, Kind::Dot),
        K::AttributeName => token_after(node, Kind::Tick),
        _ => significant(node).into_iter().next(),
    }
}

fn span(db: &dyn Db, unit: UnitSource, range: Range<usize>) -> Span {
    Span {
        source: unit.file.id(db),
        range,
    }
}

/// The byte range of a site in the current revision.
pub(crate) fn locate(db: &dyn Db, nodes: &Nodes, site: &Site) -> Option<Span> {
    match site {
        Site::Expr(arena, e) => {
            let unit = arena.unit();
            let node = node_at(db, nodes, unit, map_of(db, *arena).expr_node(*e)?)?;
            let t = designator_token(&node)?;
            Some(span(db, unit, t.text_range()))
        }
        Site::Path(arena, e, seg) => {
            let unit = arena.unit();
            let node = node_at(db, nodes, unit, map_of(db, *arena).expr_node(*e)?)?;
            let path = node.children().find(|n| n.kind() == K::ExternalPathname)?;
            let t = path
                .child_tokens()
                .filter(|t| matches!(t.kind(), Kind::Identifier | Kind::ExtendedIdentifier))
                .nth(*seg as usize)?;
            Some(span(db, unit, t.text_range()))
        }
        Site::Arch(arena, e) => {
            let unit = arena.unit();
            let node = node_at(db, nodes, unit, map_of(db, *arena).expr_node(*e)?)?;
            let parent = node.parent()?;
            let mut paren = false;
            for el in parent.children_with_tokens() {
                match el {
                    SyntaxElement::Token(t) if t.kind() == Kind::LeftParen => paren = true,
                    SyntaxElement::Node(n) if paren => {
                        let t = significant(&n).into_iter().next()?;
                        return Some(span(db, unit, t.text_range()));
                    }
                    _ => {}
                }
            }
            None
        }
        Site::Use {
            scope,
            clause,
            name,
            seg,
        } => {
            let unit = scope.arena.unit();
            let cached = nodes.1.borrow().get(scope).cloned();
            let clauses = match cached {
                Some(c) => c,
                None => {
                    let owner = region_node(db, *scope)?;
                    let c = Arc::new(use_nodes(
                        &owner,
                        scope.region == ItemTree::ROOT,
                        scope.arena,
                    ));
                    nodes.1.borrow_mut().insert(*scope, c.clone());
                    c
                }
            };
            let clause = clauses.get(*clause as usize)?;
            let names: Vec<SyntaxNode> = clause
                .children()
                .filter(|n| matches!(n.kind(), K::SimpleName | K::SelectedName))
                .collect();
            let n = names.get(*name as usize)?;
            let t = significant(n)
                .into_iter()
                .filter(|t| is_designator(t.kind()))
                .nth(*seg as usize)?;
            Some(span(db, unit, t.text_range()))
        }
        Site::Label(b, stmt) => {
            let unit = b.unit();
            let (_, map) = hir::body_with_source_map(db, *b);
            let node = node_at(db, nodes, unit, map.stmt_node(*stmt)?)?;
            // The loop label, or the keyword of a statement without one.
            let t = match crate::syntax::ast::loop_label(&node) {
                Some(name) => significant(&name).into_iter().next()?,
                None => significant(&node).into_iter().find(|t| {
                    let text = t.text();
                    text.eq_ignore_ascii_case("exit") || text.eq_ignore_ascii_case("next")
                })?,
            };
            Some(span(db, unit, t.text_range()))
        }
        Site::Decl(k) => decl_span_in(db, nodes, k),
        Site::Item(arena, d, index) => {
            let unit = arena.unit();
            let it = items(db, *arena);
            let Src::Ast(ast) = it.tree().decls.get(d.0 as usize)?.src else {
                return None;
            };
            let node = ast_node(db, unit, ast)?;
            nodes
                .item(db, unit, &node, *index)
                .map(|r| span(db, unit, r))
        }
        Site::RegionItem(scope, index) => {
            let unit = scope.arena.unit();
            let node = region_node(db, *scope)?;
            nodes
                .item(db, unit, &node, *index)
                .map(|r| span(db, unit, r))
        }
        Site::Alternative(scope) => {
            let unit = scope.arena.unit();
            let it = items(db, scope.arena);
            let crate::hir::Owner::Alternative {
                label: Some(label), ..
            } = &it.tree().regions.get(scope.region.0 as usize)?.owner
            else {
                return None;
            };
            let node = region_node(db, *scope)?;
            let t = significant(&node)
                .into_iter()
                .find(|t| t.kind() == Kind::Identifier && Name::new(t.text()) == *label)?;
            Some(span(db, unit, t.text_range()))
        }
        Site::BlockSpec(scope) => {
            let unit = scope.arena.unit();
            let node = region_node(db, *scope)?;
            let spec = node
                .children()
                .find(|n| n.kind() == K::BlockSpecification)?;
            let t = significant(&spec).into_iter().next()?;
            Some(span(db, unit, t.text_range()))
        }
        Site::Target(u, seg) => {
            let node = ast_node(db, *u, u.ast)?;
            let unit = crate::syntax::ast::LibraryUnit::cast(node)?;
            let target = unit.target()?;
            let t = significant(&target)
                .into_iter()
                .filter(|t| is_designator(t.kind()))
                .nth(*seg as usize)?;
            Some(span(db, *u, t.text_range()))
        }
    }
}

/// The first token of each entity designator or instantiation-list label
/// below `node`.
fn item_ranges(node: &SyntaxNode) -> Vec<Option<Range<usize>>> {
    let list = node
        .descendants()
        .find(|n| matches!(n.kind(), K::EntityNameList | K::InstantiationList));
    let Some(list) = list else {
        return Vec::new();
    };
    list.children()
        .filter(|n| n.kind() != K::Signature)
        .map(|n| Some(significant(&n).first()?.text_range()))
        .collect()
}

/// The syntax node that owns a region.
fn region_node(db: &dyn Db, scope: ScopeId) -> Option<SyntaxNode> {
    let unit = scope.arena.unit();
    let it = items(db, scope.arena);
    let region = it.tree().regions.get(scope.region.0 as usize)?;
    let ast = match (&region.owner, scope.arena) {
        (Owner::Unit(_), _) => unit.ast,
        (Owner::Decl(d), _) => match it.tree().decl(*d).src {
            Src::Ast(a) => a,
            Src::Stmt(_) | Src::Label | Src::Implicit => return None,
        },
        (
            Owner::Process { ast }
            | Owner::Block { ast }
            | Owner::ForGenerate { ast }
            | Owner::Alternative { ast, .. }
            | Owner::BlockConfiguration { ast, .. }
            | Owner::ComponentConfiguration { ast, .. },
            _,
        ) => *ast,
        (Owner::Body, Arena::Body(BodyId::Process(_, a) | BodyId::Subprogram(_, a))) => a,
        _ => return None,
    };
    ast_node(db, unit, ast)
}

/// The use clauses and context references of a region's node, in order.
fn use_nodes(node: &SyntaxNode, root: bool, arena: Arena) -> Vec<SyntaxNode> {
    let mut out = Vec::new();
    let is_use = |n: &SyntaxNode| matches!(n.kind(), K::UseClause | K::ContextReference);
    if root
        && let Arena::Unit(_) = arena
        && let Some(unit) = crate::syntax::ast::LibraryUnit::cast(node.clone())
    {
        if let crate::syntax::ast::LibraryUnit::Context(c) = &unit {
            out.extend(
                crate::syntax::ast::AstNode::syntax(c)
                    .children()
                    .filter(is_use),
            );
            return out;
        }
        if let Some(parent) = node.parent() {
            out.extend(parent.children().filter(is_use));
        }
    }
    if node.kind() == K::BlockConfiguration {
        out.extend(node.children().filter(|n| n.kind() == K::UseClause));
        return out;
    }
    let mut holders = vec![node.clone()];
    for n in node.children() {
        if matches!(
            n.kind(),
            K::GenerateStatementBody | K::ProtectedTypeDefinition | K::ProtectedTypeBody
        ) {
            holders.push(n);
        }
    }
    for h in holders {
        if let Some(part) = h.children().find(|n| n.kind() == K::DeclarativePart) {
            out.extend(part.children().filter(|n| n.kind() == K::UseClause));
        }
    }
    out
}

/// The defining name of a declaration.
pub fn decl_span(db: &dyn Db, key: &DeclKey) -> Option<Span> {
    decl_span_in(db, &Nodes::default(), key)
}

/// The same with the nodes of its unit at hand.
pub(crate) fn decl_span_in(db: &dyn Db, nodes: &Nodes, key: &DeclKey) -> Option<Span> {
    let (it, d) = decl_of(db, key)?;
    let decl = it.tree().decl(d).clone();
    let unit = key.arena.unit();
    let node = match decl.src {
        Src::Ast(ast) => ast_node(db, unit, ast)?,
        Src::Stmt(s) => {
            let Arena::Body(b) = key.arena else {
                return None;
            };
            let (_, map) = hir::body_with_source_map(db, b);
            let node = node_at(db, nodes, unit, map.stmt_node(s)?)?;
            // The parameter of a loop stands before its statements.
            let parameter = decl.kind == DeclKind::LoopParameter;
            let scheme = |n: &SyntaxNode| parameter && n.kind() == K::IterationScheme;
            let head = node.children().find(scheme);
            head.unwrap_or(node)
        }
        Src::Label => {
            let scope = ScopeId {
                arena: key.arena,
                region: it.tree().region_of_decl(d),
            };
            let range = nodes.labels(db, scope).get(&d)?.clone();
            return Some(span(db, unit, range));
        }
        Src::Implicit => return None,
    };
    let names = nodes.defining_names(db, unit, &node);
    let pick = match decl.kind {
        DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. } => {
            // The names of the type and of its primary unit stand first, each
            // only where it is not missing.
            let of = |i: usize, kind: K| {
                names
                    .get(i)
                    .and_then(SyntaxNode::parent)
                    .is_some_and(|p| p.kind() == kind)
            };
            let first = usize::from(of(0, K::TypeDeclaration));
            let secondary = decl.kind == DeclKind::PhysicalUnit { primary: false };
            let missing = usize::from(secondary && !of(first, K::PrimaryUnitDeclaration));
            (first + decl.sub as usize)
                .checked_sub(missing)
                .and_then(|i| names.get(i))
        }
        DeclKind::GenerateParameter | DeclKind::LoopParameter => names.iter().find(|n| {
            n.parent()
                .is_some_and(|p| p.kind() == K::ParameterSpecification)
        }),
        _ => names.get(decl.sub as usize),
    };
    let token = match pick {
        Some(n) => significant(n).into_iter().next(),
        None => significant(&node)
            .into_iter()
            .find(|t| is_designator(t.kind())),
    }?;
    Some(span(db, unit, token.text_range()))
}

/// The label of the statement `s` of a body, or the whole statement when it
/// has none.
pub(crate) fn label_span(
    db: &dyn Db,
    nodes: &Nodes,
    arena: Arena,
    s: crate::hir::StmtId,
) -> Option<std::ops::Range<usize>> {
    let key = map_of(db, arena).stmt_node(s)?;
    let node = node_at(db, nodes, arena.unit(), key)?;
    let label = crate::syntax::ast::statement_label(&node).and_then(|l| l.name());
    Some(label.map_or_else(|| node.text_range(), |t| t.text_range()))
}

/// The range of each label the region `scope` declares for a statement of its
/// statement part, not inside nested blocks, generates, processes or
/// subprograms. Labels of one name are told apart by their order.
fn region_labels(db: &dyn Db, scope: ScopeId) -> FastMap<DeclId, Range<usize>> {
    let mut out = FastMap::default();
    let Some(root) = region_node(db, scope) else {
        return out;
    };
    let it = items(db, scope.arena);
    let tree = it.tree();
    let mut declared: FastMap<&Name, VecDeque<DeclId>> = FastMap::default();
    for e in &tree.region(scope.region).entries {
        if let EntryKind::Decl(d) = e.kind
            && tree.decl(d).src == Src::Label
            && let Some(name) = &tree.decl(d).name
        {
            declared.entry(name).or_default().push_back(d);
        }
    }
    let mut visited = 0;
    let mut stack: Vec<SyntaxNode> = root.children().collect();
    stack.reverse();
    while let Some(n) = stack.pop() {
        visited += 1;
        if let Some(label) = n.children().find(|c| c.kind() == K::Label)
            && let Some(t) = significant(&label)
                .into_iter()
                .find(|t| is_designator(t.kind()))
            && let Some(d) = declared
                .get_mut(&Name::new(t.text()))
                .and_then(VecDeque::pop_front)
        {
            out.insert(d, t.text_range());
        }
        if matches!(
            n.kind(),
            K::ProcessStatement
                | K::BlockStatement
                | K::ForGenerate
                | K::IfGenerate
                | K::CaseGenerate
                | K::SubprogramBody
        ) {
            continue;
        }
        let mut children: Vec<SyntaxNode> = n.children().collect();
        children.reverse();
        stack.extend(children);
    }
    db.note_steps("label search", visited);
    out
}

/// Defining names below a declaration node in preorder, without entering
/// nested items.
fn defining_names(node: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut out = Vec::new();
    let mut stack: Vec<SyntaxNode> = node.children().collect();
    stack.reverse();
    while let Some(n) = stack.pop() {
        if n.kind() == K::DefiningName {
            out.push(n);
            continue;
        }
        if index::is_item(n.kind()) {
            continue;
        }
        let mut children: Vec<SyntaxNode> = n.children().collect();
        children.reverse();
        stack.extend(children);
    }
    out
}

/// The defining name a definition navigates to, of a declaration or a
/// design unit.
pub(crate) fn def_span_in(db: &dyn Db, nodes: &Nodes, def: &Def) -> Option<Span> {
    match def {
        Def::Decl(k) => decl_span_in(db, nodes, k),
        Def::Unit(u) => {
            let node = ast_node(db, *u, u.ast)?;
            let unit = crate::syntax::ast::LibraryUnit::cast(node)?;
            Some(span(db, *u, unit.name()?.text_range()))
        }
        _ => None,
    }
}
