//! The project-wide index result: units with spans and dependencies, a
//! deterministic analysis order, dependency cycles and all diagnostics.
use super::context::{Dep, context_of};
use super::units::{
    UnitStub, ast_id_map, config_arch_node, context_nodes, file_units, item_names, library_units,
    path, ref_nodes, ref_parts,
};
use super::{Issue, Loc, Site, UnitId, UnitKind, UnitSource, code};
use crate::base::{Diagnostic, FileId, Name, Span};
use crate::db::{Db, Origin, Project, parse};
use crate::syntax::SyntaxKind;
use crate::syntax::ast::{AstNode, LibraryUnit, SimpleName};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dependency {
    Unit(UnitId),
    /// A unit of a library the host declared external.
    External {
        library: Name,
        name: Name,
    },
}

impl fmt::Display for Dependency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit(id) => id.fmt(f),
            Self::External { library, name } => write!(f, "{library}.{name}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitInfo {
    pub id: UnitId,
    pub file: FileId,
    pub path: Arc<str>,
    /// From the unit's first reserved word through its final semicolon.
    pub range: Range<usize>,
    /// The entity a configuration configures or the package an instantiation
    /// instantiates, resolved when possible and as written otherwise.
    pub target: Option<UnitId>,
    /// Direct dependencies, sorted.
    pub deps: Vec<Dependency>,
    /// Architectures named by entity aspects and direct instantiations that
    /// exist, sorted. They are bound at elaboration and impose no order.
    pub binds: Vec<UnitId>,
    /// Such architectures that do not exist, sorted.
    pub unresolved: Vec<UnitId>,
    /// STD.STANDARD, used implicitly by every design unit other than a
    /// context declaration and STANDARD itself, when it resolves or its
    /// library is external. It orders analysis like `deps`.
    pub implicit: Option<Dependency>,
    /// The unit comes from a bundled standard library file.
    pub bundled: bool,
}

/// Which units a report lists in full.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Listing {
    /// The host's units; bundled units they reach are named in
    /// [`IndexReport::bundled`].
    Host,
    /// Every unit, bundled ones included.
    All,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct IndexReport {
    /// Sorted by library, primary unit name, primary before secondary units,
    /// architecture name, path and position.
    pub units: Vec<UnitInfo>,
    /// An analysis order as indices into `units`: every unit follows the
    /// units it depends on, except along a reported cycle. Ties are broken by
    /// the order of `units`.
    pub order: Vec<usize>,
    /// Units of external libraries that the project references.
    pub external: Vec<(Name, Name)>,
    /// Bundled units that the listed units depend on, directly or through
    /// other bundled units, when they are not listed themselves. Sorted.
    pub bundled: Vec<UnitId>,
    /// Lexical, syntax and index diagnostics, sorted by path and position.
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
}

fn unit_at(db: &dyn Db, source: UnitSource) -> Option<LibraryUnit> {
    let tree = &parse(db, source.file).tree;
    let ptr = ast_id_map(db, source.file).ptr(source.ast)?.clone();
    LibraryUnit::cast(ptr.to_node(tree)?)
}

/// The byte range a site denotes in the current revision.
fn locate(db: &dyn Db, site: Site) -> Span {
    let range = unit_at(db, site.unit).and_then(|unit| {
        let seg_range = |node, seg: u32| -> Option<Range<usize>> {
            path(&node)?.into_iter().nth(seg as usize).map(|(_, r)| r)
        };
        let fallback = unit.name().map(|t| t.text_range());
        match site.loc {
            Loc::UnitName => fallback.clone(),
            Loc::Preceding => super::units::preceding_items(&unit),
            Loc::Target { seg } => unit.target().and_then(|t| seg_range(t, seg)),
            Loc::Context { item, name, seg } => {
                let node = item_names(context_nodes(&unit).get(item as usize)?)
                    .into_iter()
                    .nth(name as usize)?;
                match SimpleName::cast(node.clone()) {
                    Some(simple) if node.parent()?.kind() == SyntaxKind::LibraryClause => {
                        simple.token().map(|t| t.text_range())
                    }
                    _ if seg == Loc::WHOLE => Some(node.text_range()),
                    _ => seg_range(node, seg),
                }
            }
            Loc::Ref { index, seg } => {
                let (name, arch) = ref_parts(ref_nodes(unit.syntax()).get(index as usize)?);
                if seg == Loc::ARCH {
                    arch.map(|a| a.text_range())
                } else {
                    seg_range(name?, seg)
                }
            }
            Loc::ConfigArch => config_arch_node(&unit).map(|n| n.text_range()),
        }
        .or(fallback)
    });
    Span {
        source: site.unit.file.id(db),
        range: range.unwrap_or(0..0),
    }
}

fn diagnostic(db: &dyn Db, issue: &Issue) -> (Arc<str>, Diagnostic) {
    let mut d = Diagnostic::error(issue.code, locate(db, issue.site), issue.message.clone());
    d.related = issue
        .related
        .iter()
        .map(|(site, note)| (locate(db, *site), note.clone()))
        .collect();
    (issue.site.unit.file.path(db), d)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    id: UnitId,
    source: UnitSource,
    path: Arc<str>,
    ordinal: u32,
    target: Option<UnitId>,
    deps: Vec<Dep>,
    implicit: Option<Dep>,
    standard_missing: bool,
    standard_kind: Option<UnitKind>,
    binds: Vec<(UnitId, bool)>,
    bundled: bool,
}

impl Node {
    /// Primary units first, then architectures by name, then the body.
    fn key(&self) -> (Name, Name, u8, Option<Name>, Arc<str>, u32) {
        let rank = match self.id.kind {
            UnitKind::Architecture => 1,
            UnitKind::PackageBody => 2,
            _ => 0,
        };
        (
            self.id.library.clone(),
            self.id.primary.clone(),
            rank,
            self.id.secondary.clone(),
            self.path.clone(),
            self.ordinal,
        )
    }
}

/// The node of one design unit, with the issues its context raises.
fn node(db: &dyn Db, project: Project, source: UnitSource, stub: &UnitStub) -> (Node, Vec<Issue>) {
    let file = source.file;
    let library = file.library(db);
    let context = context_of(db, project, source);
    let (primary, secondary) = match stub.kind {
        UnitKind::Architecture => (
            stub.target
                .as_ref()
                .map_or(stub.name.clone(), |t| t.name.clone()),
            Some(stub.name.clone()),
        ),
        _ => (stub.name.clone(), None),
    };
    let target = match stub.kind {
        UnitKind::Configuration | UnitKind::PackageInstance => {
            let resolved = context.target.clone();
            resolved.or_else(|| {
                let t = stub.target.as_ref()?;
                Some(UnitId {
                    library: t
                        .library
                        .clone()
                        .filter(|l| l.as_str() != "work")
                        .unwrap_or_else(|| library.clone()),
                    kind: if stub.kind == UnitKind::Configuration {
                        UnitKind::Entity
                    } else {
                        UnitKind::Package
                    },
                    primary: t.name.clone(),
                    secondary: None,
                })
            })
        }
        _ => None,
    };
    let node = Node {
        id: UnitId {
            library,
            kind: stub.kind,
            primary,
            secondary,
        },
        source,
        path: file.path(db),
        ordinal: stub.ordinal,
        target,
        deps: context.deps.clone(),
        implicit: context.implicit.clone(),
        standard_missing: context.standard_missing,
        standard_kind: context.standard_kind,
        binds: context.binds.clone(),
        bundled: matches!(file.origin(db), Origin::Bundled(_)),
    };
    (node, context.issues.clone())
}

/// Index the units of the project, order them and collect diagnostics.
/// `listing` chooses whether bundled units are listed in full or only named
/// when the host's units reach them; only the units examined are parsed.
#[salsa::tracked(returns(clone))]
pub fn report(db: &dyn Db, project: Project, listing: Listing) -> Arc<IndexReport> {
    db.note_execution("report");
    let mut diagnostics = Vec::new();
    let mut seen_files = BTreeSet::new();
    for &file in project.files(db).iter() {
        let bundled = matches!(file.origin(db), Origin::Bundled(_));
        if bundled && listing == Listing::Host {
            continue;
        }
        if seen_files.insert(file.id(db)) {
            let path = file.path(db);
            for d in &parse(db, file).diagnostics {
                diagnostics.push((path.clone(), Diagnostic::from(d)));
            }
        }
    }
    let (nodes, issues, order) = nodes(db, project, listing);
    for issue in &issues {
        diagnostics.push(diagnostic(db, issue));
    }
    diagnostics.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    diagnostics.dedup();
    listed(db, nodes, order, listing, diagnostics)
}

/// One design unit as the index sees it, free of byte offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureUnit {
    pub source: UnitSource,
    pub id: UnitId,
    /// The units of the context, the entity of an architecture and the
    /// like, as `(library, primary unit name)`; a secondary unit counts as
    /// its primary unit.
    pub uses: Vec<(Name, Name)>,
    /// The unit comes from a bundled standard library file.
    pub bundled: bool,
}

/// The units of the project and the index's own issues, which hold no byte
/// offsets: an edit inside a declaration or a body leaves them unchanged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Structure {
    /// The host's units and the bundled units they reach, sorted like the
    /// units of [`report`].
    pub units: Vec<StructureUnit>,
    /// What [`report`] reports besides lexical and syntax errors.
    pub issues: Vec<Issue>,
}

/// The [`Structure`] of the host's units.
#[salsa::tracked(returns(clone))]
pub fn structure(db: &dyn Db, project: Project) -> Arc<Structure> {
    db.note_execution("structure");
    let (nodes, issues, _) = nodes(db, project, Listing::Host);
    let group = |id: &UnitId| (id.library.clone(), id.primary.clone());
    let units = nodes
        .into_iter()
        .map(|n| {
            let mut uses: Vec<(Name, Name)> = Vec::new();
            for dep in n.deps.iter().chain(&n.implicit) {
                if let Dep::Unit(id, _, _) = dep {
                    uses.push(group(id));
                }
            }
            uses.extend(n.target.iter().map(group));
            uses.extend(n.binds.iter().map(|(id, _)| group(id)));
            uses.sort();
            uses.dedup();
            StructureUnit {
                source: n.source,
                id: n.id,
                uses,
                bundled: n.bundled,
            }
        })
        .collect();
    Arc::new(Structure { units, issues })
}

/// The diagnostic of an issue of [`Structure::issues`] with the path that
/// [`report`] gives it, located in the current text.
pub fn issue_diagnostic(db: &dyn Db, issue: &Issue) -> (Arc<str>, Diagnostic) {
    diagnostic(db, issue)
}

/// The units of the project sorted like the units of a report, the issues
/// besides lexical and syntax errors, and an analysis order.
fn nodes(db: &dyn Db, project: Project, listing: Listing) -> (Vec<Node>, Vec<Issue>, Vec<usize>) {
    let mut issues = Vec::new();
    let mut libraries = BTreeSet::new();
    let mut nodes = Vec::new();
    for &file in project.files(db).iter() {
        let bundled = matches!(file.origin(db), Origin::Bundled(_));
        if bundled && listing == Listing::Host {
            continue;
        }
        libraries.insert(file.library(db));
        for stub in file_units(db, file).units().iter() {
            let source = UnitSource {
                file,
                ast: stub.ast,
            };
            let (node, raised) = node(db, project, source, stub);
            issues.extend(raised);
            nodes.push(node);
        }
    }
    // Bundled units the listed units reach, followed through each other.
    let mut known: HashSet<UnitSource> = nodes.iter().map(|n| n.source).collect();
    let mut queue: VecDeque<UnitSource> = VecDeque::new();
    let reach = |n: &Node, known: &mut HashSet<UnitSource>, queue: &mut VecDeque<UnitSource>| {
        for dep in n.deps.iter().chain(&n.implicit) {
            if let Dep::Unit(_, source, _) = dep
                && known.insert(*source)
            {
                queue.push_back(*source);
            }
        }
    };
    for n in &nodes {
        reach(n, &mut known, &mut queue);
    }
    while let Some(source) = queue.pop_front() {
        let Some(stub) = file_units(db, source.file).get(source.ast).cloned() else {
            continue;
        };
        // Problems inside reached bundled units are the consequence of a
        // host unit, such as a duplicate, which is reported at the host's
        // copy; a full listing reports them.
        let (node, _) = node(db, project, source, &stub);
        reach(&node, &mut known, &mut queue);
        nodes.push(node);
    }
    for library in libraries {
        issues.extend(library_units(db, project, library).issues.iter().cloned());
    }
    nodes.sort_by_key(Node::key);
    // A project without STD.STANDARD gets one diagnostic, at the first unit
    // that needs it.
    if let Some(first) = nodes.iter().find(|n| n.standard_missing) {
        issues.push(Issue {
            code: code::MISSING_UNIT,
            site: Site {
                unit: first.source,
                loc: Loc::UnitName,
            },
            message: "no package std.standard, which every design unit uses implicitly".to_owned(),
            related: Vec::new(),
        });
    }
    // A STANDARD of another kind is reported once, at its declaration.
    if let Some(kind) = nodes.iter().find_map(|n| n.standard_kind) {
        let declared = nodes.iter().find(|n| {
            n.id.library.as_str() == "std"
                && n.id.primary.as_str() == "standard"
                && n.id.kind == kind
        });
        let first = nodes.iter().find(|n| n.standard_kind.is_some());
        if let Some(at) = declared.or(first) {
            issues.push(Issue {
                code: code::WRONG_KIND,
                site: Site {
                    unit: at.source,
                    loc: Loc::UnitName,
                },
                message: format!(
                    "std.standard is {} {}, expected the package every design unit uses implicitly",
                    if kind == UnitKind::Entity { "an" } else { "a" },
                    kind.word()
                ),
                related: Vec::new(),
            });
        }
    }

    let index: HashMap<UnitSource, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.source, i))
        .collect();
    // Edges from a unit to the units it depends on, with the site of each.
    let mut edges: Vec<Vec<(usize, Site)>> = vec![Vec::new(); nodes.len()];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        for dep in node.deps.iter().chain(&node.implicit) {
            let Dep::Unit(_, source, site) = dep else {
                continue;
            };
            let Some(&j) = index.get(source) else {
                continue;
            };
            if j == i {
                // A context declaration reports its own reference cycle.
                if node.id.kind == UnitKind::Context {
                    continue;
                }
                issues.push(Issue {
                    code: code::DEPENDENCY_CYCLE,
                    site: *site,
                    message: format!("design unit {} depends on itself", node.id),
                    related: Vec::new(),
                });
            } else if !edges[i].iter().any(|(k, _)| *k == j) {
                edges[i].push((j, *site));
                dependents[j].push(i);
            }
        }
    }
    let order = analysis_order(&nodes, &edges, &dependents, &mut issues);
    (nodes, issues, order)
}

/// The report of the units of [`nodes`].
fn listed(
    db: &dyn Db,
    nodes: Vec<Node>,
    order: Vec<usize>,
    listing: Listing,
    diagnostics: Vec<(Arc<str>, Diagnostic)>,
) -> Arc<IndexReport> {
    // In a host listing, bundled units are named, not listed.
    let listed = |n: &Node| listing == Listing::All || !n.bundled;
    let bundled: Vec<UnitId> = nodes
        .iter()
        .filter(|n| !listed(n))
        .map(|n| n.id.clone())
        .collect();
    let mut position = vec![None; nodes.len()];
    let mut count = 0;
    for (i, n) in nodes.iter().enumerate() {
        if listed(n) {
            position[i] = Some(count);
            count += 1;
        }
    }
    let order = order.into_iter().filter_map(|i| position[i]).collect();
    let mut external = BTreeSet::new();
    let mut dependency = |dep: &Dep| match dep {
        Dep::Unit(id, _, _) => Dependency::Unit(id.clone()),
        Dep::External(library, name) => {
            external.insert((library.clone(), name.clone()));
            Dependency::External {
                library: library.clone(),
                name: name.clone(),
            }
        }
    };
    let units = nodes
        .into_iter()
        .filter(|n| listed(n))
        .map(|node| {
            let mut deps = BTreeSet::new();
            for dep in &node.deps {
                deps.insert(dependency(dep));
            }
            let implicit = node.implicit.as_ref().map(&mut dependency);
            let range = unit_at(db, node.source).map_or(0..0, |u| u.syntax().text_range());
            let mut binds: Vec<UnitId> = Vec::new();
            let mut unresolved: Vec<UnitId> = Vec::new();
            for (id, found) in &node.binds {
                if *found { &mut binds } else { &mut unresolved }.push(id.clone());
            }
            binds.sort();
            unresolved.sort();
            UnitInfo {
                id: node.id,
                file: node.source.file.id(db),
                path: node.path,
                range,
                target: node.target,
                deps: {
                    let mut deps: Vec<Dependency> = deps.into_iter().collect();
                    deps.sort_by_key(dep_key);
                    deps
                },
                binds,
                unresolved,
                implicit,
                bundled: node.bundled,
            }
        })
        .collect();
    Arc::new(IndexReport {
        units,
        order,
        external: external.into_iter().collect(),
        bundled,
        diagnostics,
    })
}

/// Dependencies sort by library, unit name and architecture.
fn dep_key(dep: &Dependency) -> (Name, Name, Option<Name>, Option<UnitKind>) {
    match dep {
        Dependency::Unit(id) => (
            id.library.clone(),
            id.primary.clone(),
            id.secondary.clone(),
            Some(id.kind),
        ),
        Dependency::External { library, name } => (library.clone(), name.clone(), None, None),
    }
}

/// Kahn's algorithm, taking the first ready unit in sorted order. When only
/// cycles remain, the first unit on a cycle is reported and emitted.
fn analysis_order(
    nodes: &[Node],
    edges: &[Vec<(usize, Site)>],
    dependents: &[Vec<usize>],
    issues: &mut Vec<Issue>,
) -> Vec<usize> {
    let mut pending: Vec<usize> = edges.iter().map(Vec::len).collect();
    let mut done = vec![false; nodes.len()];
    let mut ready: BTreeSet<usize> = (0..nodes.len()).filter(|&i| pending[i] == 0).collect();
    let mut order = Vec::with_capacity(nodes.len());
    while order.len() < nodes.len() {
        let next = match ready.pop_first() {
            Some(next) => next,
            None => {
                let (start, cycle) = (0..nodes.len())
                    .filter(|&i| !done[i])
                    .find_map(|i| cycle_from(i, edges, &done).map(|c| (i, c)))
                    .expect("a blocked unit lies on a cycle");
                let site = edges[start]
                    .iter()
                    .find(|(j, _)| *j == cycle[1])
                    .map(|(_, s)| *s)
                    .expect("cycle edge");
                let chain: Vec<String> = cycle.iter().map(|&i| nodes[i].id.to_string()).collect();
                // A cycle of context declarations is a context reference
                // cycle, which the first context on it already reports.
                if cycle.iter().any(|&i| nodes[i].id.kind != UnitKind::Context) {
                    issues.push(Issue {
                        code: code::DEPENDENCY_CYCLE,
                        site,
                        message: format!("circular dependency: {}", chain.join(" -> ")),
                        related: Vec::new(),
                    });
                }
                start
            }
        };
        if done[next] {
            continue;
        }
        done[next] = true;
        order.push(next);
        for &d in &dependents[next] {
            pending[d] -= 1;
            if pending[d] == 0 && !done[d] {
                ready.insert(d);
            }
        }
    }
    order
}

/// The shortest path from `start` back to itself over unfinished units,
/// as a list beginning and ending with `start`.
fn cycle_from(start: usize, edges: &[Vec<(usize, Site)>], done: &[bool]) -> Option<Vec<usize>> {
    let mut parent: BTreeMap<usize, usize> = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(at) = queue.pop_front() {
        let mut next: Vec<usize> = edges[at]
            .iter()
            .map(|(j, _)| *j)
            .filter(|&j| !done[j])
            .collect();
        next.sort_unstable();
        for j in next {
            if j == start {
                let mut back = vec![at];
                while *back.last().expect("nonempty") != start {
                    back.push(parent[back.last().expect("nonempty")]);
                }
                back.reverse();
                back.push(start);
                return Some(back);
            }
            if let std::collections::btree_map::Entry::Vacant(e) = parent.entry(j) {
                e.insert(at);
                queue.push_back(j);
            }
        }
    }
    None
}
