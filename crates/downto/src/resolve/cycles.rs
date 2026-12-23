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
use super::data::{exprs, instance_target, items, name_path, unit_kind};
use super::{Arena, Container};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{Actual, Assoc, DeclData, DeclKind, EntryKind, Expr, Owner, RegionData, Seg};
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

/// Whether `unit` names itself or lies on a cycle of the units it names
/// (see [`named_packages_query`]): it would have to be analysed before
/// itself (LRM 13.5), which the unit index or name resolution reports
/// (DT0211). Read from the text alone, before anything is resolved.
pub fn depends_on_itself(db: &dyn Db, project: Project, unit: UnitSource) -> bool {
    exporter(db, unit)
        && (named_packages_query(db, project, unit.file, unit.ast).contains(&unit)
            || !cycle_peers_query(db, project, unit.file, unit.ast).is_empty())
}

/// Whether an instantiation, interface package or instance unit `site`,
/// or an instance it is seen through, lies in a unit that depends on itself
/// ([`depends_on_itself`]). Its generics then have no values to be
/// computed from: computing them would need themselves.
pub fn site_depends_on_itself(db: &dyn Db, project: Project, site: &Container) -> bool {
    match site {
        Container::Unit(u) => depends_on_itself(db, project, *u),
        Container::Decl(k) => {
            depends_on_itself(db, project, k.arena.unit())
                || k.instance
                    .as_ref()
                    .is_some_and(|i| site_depends_on_itself(db, project, &i.container))
        }
    }
}

/// A package, package instance or context declaration of the host: the
/// units whose exports, or for a context declaration whose imports,
/// can depend on each other. Bundled units name no host unit, so they lie
/// on no cycle with one.
fn exporter(db: &dyn Db, u: UnitSource) -> bool {
    !matches!(u.file.origin(db), Origin::Bundled(_))
        && matches!(
            unit_kind(db, u),
            Some(UnitKind::Package | UnitKind::PackageInstance | UnitKind::Context)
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
            if matches!(
                stub.kind,
                UnitKind::Package | UnitKind::PackageInstance | UnitKind::Context
            ) {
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

/// A place in an item tree: a region and an entry ordinal.
type Place = (usize, u32);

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
        if exporter(db, u) && !out.contains(&u) {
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
    // Places are (region, ordinal) of the unit's item tree. A declaration
    // of an interface list belongs to the region the list opens into, at
    // the list's entry.
    let mut opens: FastMap<usize, u32> = FastMap::default();
    for region in &tree.regions {
        for e in &region.entries {
            match &e.kind {
                EntryKind::Decl(d) => {
                    if let Some(r) = tree.decls.get(d.0 as usize).and_then(|d| d.region) {
                        opens.insert(r.0 as usize, e.ordinal);
                    }
                }
                EntryKind::Interface(r) => {
                    opens.insert(r.0 as usize, e.ordinal);
                }
                _ => {}
            }
        }
    }
    let mut place_of: Vec<Option<Place>> = vec![None; tree.decls.len()];
    let mut by_name: FastMap<&Name, Vec<Place>> = FastMap::default();
    for (ri, region) in tree.regions.iter().enumerate() {
        for e in &region.entries {
            if let EntryKind::Decl(d) = &e.kind
                && let Some(decl) = tree.decls.get(d.0 as usize)
            {
                place_of[d.0 as usize] = Some((ri, e.ordinal));
                let at = match (&region.owner, region.parent) {
                    (Owner::Interface(_), Some(p)) => {
                        (p.0 as usize, opens.get(&ri).copied().unwrap_or(0))
                    }
                    _ => (ri, e.ordinal),
                };
                if let Some(n) = &decl.name {
                    by_name.entry(n).or_default().push(at);
                }
            }
        }
    }
    // Whether something at `from` precedes `to` in its region or in a
    // region around it: is visible there. `or_at` admits `from == to`.
    let precedes = |from: Place, to: Place, or_at: bool| -> bool {
        let (mut r, mut o) = to;
        loop {
            if r == from.0 && (from.1 < o || (or_at && from.1 == o)) {
                return true;
            }
            let Some(p) = tree.regions.get(r).and_then(|x| x.parent) else {
                return false;
            };
            o = opens.get(&r).copied().unwrap_or(u32::MAX);
            r = p.0 as usize;
        }
    };
    // Whether a declaration of the unit named `n` hides what `n` would
    // denote otherwise at `at`: its scope has begun there (LRM 12.2).
    // Nothing of the unit precedes its context clause.
    let declared = |n: &Name, at: Option<Place>| -> bool {
        at.is_some_and(|at| {
            by_name
                .get(n)
                .is_some_and(|ps| ps.iter().any(|&p| precedes(p, at, true)))
        })
    };
    // The use clauses of the package, at their places, and, as context
    // references expand (LRM 13.4), those of the context declarations its
    // context clause references, directly or through others, before
    // everything of the unit.
    let mut contexts: Vec<super::data::Items> = Vec::new();
    let mut todo: Vec<UnitSource> = Vec::new();
    let mut seen: FastSet<UnitSource> = FastSet::default();
    let refs = |it: &super::data::Items, todo: &mut Vec<UnitSource>| {
        let Some(root) = it.tree().regions.first() else {
            return;
        };
        for clause in root.uses.iter().filter(|c| c.context) {
            for segs in clause.names.iter().flatten() {
                if let [Seg::Name(lib), Seg::Name(name)] = segs.as_slice()
                    && let UnitLookup::Found(_, s) = lookup_unit(
                        db,
                        project,
                        library(lib).unwrap_or_else(|| lib.clone()),
                        Expect::Context,
                        name.clone(),
                        None,
                    )
                {
                    todo.push(s);
                }
            }
        }
    };
    refs(&it, &mut todo);
    while let Some(c) = todo.pop() {
        if !seen.insert(c) {
            continue;
        }
        let ci = items(db, Arena::Unit(c));
        refs(&ci, &mut todo);
        contexts.push(ci);
    }
    // A context declaration is analysed before the units referencing it,
    // so a unit it names cannot reference it (LRM 13.5).
    for &c in &seen {
        add(c, &mut out);
    }
    let own = tree
        .regions
        .iter()
        .enumerate()
        .flat_map(|(ri, r)| r.uses.iter().map(move |c| (c, Some((ri, c.ordinal)))));
    let clauses = own
        .chain(
            contexts
                .iter()
                .filter_map(|c| c.tree().regions.first())
                .flat_map(|r| r.uses.iter().map(|c| (c, None))),
        )
        .filter(|(c, _)| !c.context);
    // Paths with their places, then the libraries whose units use clauses
    // make visible by simple name from their places on: all of them, or
    // one by name.
    let mut paths: Vec<(Vec<Name>, Option<Place>)> = Vec::new();
    let mut all_of: Vec<(Name, Option<Place>)> = Vec::new();
    let mut one_of: Vec<(Name, Name, Option<Place>)> = Vec::new();
    for (clause, at) in clauses {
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
                && !declared(l, at)
            {
                all_of.push((lib, at));
            }
            if let [l, u] = path.as_slice()
                && segs.len() == 2
                && let Some(lib) = library(l)
                && !declared(l, at)
            {
                one_of.push((lib, u.clone(), at));
            }
            paths.push((path, at));
        }
    }
    for (i, d) in tree.decls.iter().enumerate() {
        let id = crate::hir::DeclId(i as u32);
        let at = place_of[i];
        match d.kind {
            DeclKind::Alias { .. }
            | DeclKind::PackageInstance
            | DeclKind::InterfacePackage { .. } => {
                if let Some(path) = super::data::decl_target(db, Arena::Unit(unit), id) {
                    paths.push((path.to_vec(), at));
                }
            }
            DeclKind::Subtype => {
                let exprs = exprs(db, Arena::Unit(unit));
                if let crate::hir::DeclData::Subtype(e) = exprs.decl(id) {
                    let mark = match exprs.expr(*e) {
                        Expr::Subtype(si) => name_path(&exprs, si.mark),
                        _ => name_path(&exprs, *e),
                    };
                    paths.extend(mark.map(|m| (m, at)));
                }
            }
            _ => {}
        }
    }
    // The names in the actuals of generic maps: of the unit as an instance
    // or a package with a generic map, and of the instantiations it declares.
    let ex = exprs(db, Arena::Unit(unit));
    let mut maps: Vec<(&[Assoc], Option<Place>)> = Vec::new();
    let unit_exprs = crate::hir::decl_exprs(db, unit);
    match unit_exprs.regions.first() {
        Some(RegionData::Instance {
            generic_map: Some(m),
            ..
        })
        | Some(RegionData::GenericMap(m)) => maps.push((m, None)),
        _ => {}
    }
    let decl_maps: Vec<(usize, Vec<Assoc>)> = (0..tree.decls.len())
        .filter_map(|i| match ex.decl(crate::hir::DeclId(i as u32)) {
            DeclData::Package {
                generic_map: Some(m),
                ..
            }
            | DeclData::Subprogram {
                generic_map: Some(m),
                ..
            } => Some((i, m.clone())),
            _ => None,
        })
        .collect();
    for (i, m) in &decl_maps {
        maps.push((m, place_of[*i]));
    }
    for (map, at) in maps {
        let mut todo: Vec<crate::hir::ExprId> = map
            .iter()
            .filter_map(|a| match a.actual {
                Actual::Expr(x) | Actual::Inertial(x) => Some(x),
                _ => None,
            })
            .collect();
        while let Some(x) = todo.pop() {
            match name_path(&ex, x) {
                Some(path) => paths.push((path, at)),
                None => crate::hir::expr_children(ex.expr(x), &mut todo),
            }
        }
    }
    if let Some(path) = instance_target(db, unit) {
        paths.push((path.to_vec(), None));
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
    // Whether a use clause at `from` is in effect at `to`.
    let in_effect = |from: Option<Place>, to: Option<Place>| match (from, to) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some(from), Some(to)) => precedes(from, to, false),
    };
    for (path, at) in &paths {
        let Some(first) = path.first() else { continue };
        if declared(first, *at) {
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
        let libs = all_of
            .iter()
            .filter(|(_, from)| in_effect(*from, *at))
            .map(|(l, _)| l)
            .chain(
                one_of
                    .iter()
                    .filter(|(_, n, from)| n == first && in_effect(*from, *at))
                    .map(|(l, _, _)| l),
            );
        for lib in libs {
            if let Some(u) = find(lib, first) {
                add(u, &mut out);
            }
        }
    }
    Arc::from(out)
}
