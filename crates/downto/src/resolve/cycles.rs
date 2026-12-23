//! Packages that name each other (LRM 13.5).
//!
//! What a package exports depends on what the names of its use clauses,
//! aliases, package instantiations and subtype declarations denote. When
//! those names reach a package whose own names reach the first one back,
//! neither package can be analysed before the other, and resolving either
//! would need its own result. Such packages never look into each other:
//! the packages each one names are read from the names as written, before
//! anything is resolved, so what resolution gives cannot depend on the
//! order in which its queries happen to run.
use super::Arena;
use super::data::{exprs, instance_target, items, name_path, unit_kind};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{DeclKind, Expr, Seg};
use crate::index::{Dep, Expect, FileAstId, UnitKind, UnitLookup, UnitSource, context_of};
use crate::index::{file_units, lookup_unit};
use std::sync::Arc;

/// Whether resolution inside `viewer` must not look into the package or
/// package instance `target`: they are different units on one cycle of
/// [`named_packages_query`].
pub(crate) fn mutual(
    db: &dyn Db,
    project: Project,
    viewer: UnitSource,
    target: UnitSource,
) -> bool {
    viewer != target
        && exporter(db, viewer)
        && exporter(db, target)
        && cycle_peers_query(db, project, viewer.file, viewer.ast).contains(&target)
}

/// A package or package instance of the host: the units whose exports
/// can depend on each other. Bundled units name no host unit, so they lie
/// on no cycle with one.
fn exporter(db: &dyn Db, u: UnitSource) -> bool {
    !matches!(u.file.origin(db), Origin::Bundled(_))
        && matches!(
            unit_kind(db, u),
            Some(UnitKind::Package | UnitKind::PackageInstance)
        )
}

/// The other host packages and package instances on a cycle through
/// `unit` of the units they name (see [`named_packages_query`]), sorted.
/// Empty for a unit on no cycle.
#[salsa::tracked(returns(clone))]
pub fn cycle_peers_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<[UnitSource]> {
    db.note_execution("cycle peers");
    naming_cycles_query(db, project)
        .get(&UnitSource { file, ast })
        .cloned()
        .unwrap_or_else(|| Arc::from([]))
}

/// For each host package or package instance on a cycle of the units
/// they name, the other units of its strongly connected component.
#[salsa::tracked(returns(clone))]
pub fn naming_cycles_query(
    db: &dyn Db,
    project: Project,
) -> Arc<FastMap<UnitSource, Arc<[UnitSource]>>> {
    db.note_execution("naming cycles");
    let mut nodes: Vec<UnitSource> = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for stub in file_units(db, file).units() {
            if matches!(stub.kind, UnitKind::Package | UnitKind::PackageInstance) {
                nodes.push(UnitSource {
                    file,
                    ast: stub.ast,
                });
            }
        }
    }
    let at: FastMap<UnitSource, usize> = nodes.iter().enumerate().map(|(i, u)| (*u, i)).collect();
    let edges: Vec<Vec<usize>> = nodes
        .iter()
        .map(|u| {
            named_packages_query(db, project, u.file, u.ast)
                .iter()
                .filter_map(|v| at.get(v).copied())
                .collect()
        })
        .collect();
    let mut out = FastMap::default();
    for component in components(&edges) {
        if component.len() < 2 {
            continue;
        }
        let mut members: Vec<UnitSource> = component.iter().map(|&i| nodes[i]).collect();
        members.sort_by_key(|u| (u.file.id(db), u.ast));
        for (i, &u) in members.iter().enumerate() {
            let peers: Vec<UnitSource> = members
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, &v)| v)
                .collect();
            out.insert(u, Arc::from(peers));
        }
    }
    Arc::new(out)
}

/// The strongly connected components of a graph (Tarjan's algorithm,
/// without recursion).
fn components(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const NONE: usize = usize::MAX;
    let n = edges.len();
    let mut index = vec![NONE; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    let mut next = 0;
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        // Each frame: a node and the position of its next edge.
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        while let Some(&mut (v, ref mut e)) = work.last_mut() {
            if let Some(&w) = edges[v].get(*e) {
                *e += 1;
                if index[w] == NONE {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    work.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(parent, _)) = work.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] == index[v] {
                let mut component = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                out.push(component);
            }
        }
    }
    out
}

/// The host packages and package instances other than itself whose
/// exports what a host package or package instance exports can depend on,
/// as its names are written: the units its context clause names, and those
/// the names of its use clauses, aliases, package instantiations,
/// interface packages and subtype declarations begin with. A name begins
/// with a unit when its first segment is a visible library and its second
/// the unit, or when its first segment is a unit that a use clause of the
/// package makes visible from a library. A first segment that the package
/// declares itself is taken to denote that declaration.
#[salsa::tracked(returns(clone))]
pub fn named_packages_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<[UnitSource]> {
    db.note_execution("named packages");
    let unit = UnitSource { file, ast };
    let mut out: Vec<UnitSource> = Vec::new();
    let add = |u: UnitSource, out: &mut Vec<UnitSource>| {
        if u != unit && exporter(db, u) && !out.contains(&u) {
            out.push(u);
        }
    };
    let context = context_of(db, project, unit);
    for dep in &context.deps {
        if let Dep::Unit(_, u, _) = dep {
            add(*u, &mut out);
        }
    }
    let work = file.library(db);
    let library = |l: &Name| -> Option<Name> {
        if !context.libraries.contains(l) {
            return None;
        }
        Some(if l.as_str() == "work" {
            work.clone()
        } else {
            l.clone()
        })
    };
    let it = items(db, Arena::Unit(unit));
    let tree = it.tree();
    let declared: FastSet<&Name> = tree.decls.iter().filter_map(|d| d.name.as_ref()).collect();
    // Paths of use clauses, then the libraries whose units they make
    // visible by simple name: all of them, or one by name.
    let mut paths: Vec<Vec<Name>> = Vec::new();
    let mut all_of: Vec<Name> = Vec::new();
    let mut one_of: Vec<(Name, Name)> = Vec::new();
    for region in &tree.regions {
        for clause in region.uses.iter().filter(|c| !c.context) {
            for segs in clause.names.iter().flatten() {
                let path: Vec<Name> = segs
                    .iter()
                    .map_while(|s| match s {
                        Seg::Name(n) => Some(n.clone()),
                        Seg::All => None,
                    })
                    .collect();
                if let [l] = path.as_slice()
                    && matches!(segs.get(1), Some(Seg::All))
                    && let Some(lib) = library(l)
                    && !declared.contains(l)
                {
                    all_of.push(lib);
                }
                if let [l, u] = path.as_slice()
                    && segs.len() == 2
                    && let Some(lib) = library(l)
                    && !declared.contains(l)
                {
                    one_of.push((lib, u.clone()));
                }
                paths.push(path);
            }
        }
    }
    for (i, d) in tree.decls.iter().enumerate() {
        let id = crate::hir::DeclId(i as u32);
        match d.kind {
            DeclKind::Alias { .. }
            | DeclKind::PackageInstance
            | DeclKind::InterfacePackage { .. } => {
                if let Some(path) = super::data::decl_target(db, Arena::Unit(unit), id) {
                    paths.push(path.to_vec());
                }
            }
            DeclKind::Subtype => {
                let exprs = exprs(db, Arena::Unit(unit));
                if let crate::hir::DeclData::Subtype(e) = exprs.decl(id) {
                    let mark = match exprs.expr(*e) {
                        Expr::Subtype(si) => name_path(&exprs, si.mark),
                        _ => name_path(&exprs, *e),
                    };
                    paths.extend(mark);
                }
            }
            _ => {}
        }
    }
    if let Some(path) = instance_target(db, unit) {
        paths.push(path.to_vec());
    }
    let find = |lib: &Name, name: &Name| match lookup_unit(
        db,
        project,
        lib.clone(),
        Expect::Primary,
        name.clone(),
        None,
    ) {
        UnitLookup::Found(_, u) => Some(u),
        _ => None,
    };
    for path in &paths {
        let Some(first) = path.first() else { continue };
        if declared.contains(first) {
            continue;
        }
        if let Some(second) = path.get(1)
            && let Some(lib) = library(first)
        {
            if let Some(u) = find(&lib, second) {
                add(u, &mut out);
            }
            continue;
        }
        for lib in all_of
            .iter()
            .chain(one_of.iter().filter(|(_, n)| n == first).map(|(l, _)| l))
        {
            if let Some(u) = find(lib, first) {
                add(u, &mut out);
            }
        }
    }
    Arc::from(out)
}
