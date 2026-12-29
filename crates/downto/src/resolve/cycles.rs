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
use crate::hir::{
    Actual, Assoc, Choice, Constraint, DeclData, DeclKind, EntryKind, Expr, ExprId, Index, Owner,
    RegionData, Resolution, Seg, Signature, SubtypeIndication, TypeDef,
};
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

/// The host packages, package instances and context declarations.
fn naming_units(db: &dyn Db, project: Project) -> Vec<UnitSource> {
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
    nodes
}

/// For each of `nodes`, those of [`naming_units`], the places there of the
/// ones it names.
fn naming_edges(db: &dyn Db, project: Project, nodes: &[UnitSource]) -> Vec<Vec<usize>> {
    let at: FastMap<UnitSource, usize> = nodes.iter().enumerate().map(|(i, u)| (*u, i)).collect();
    nodes
        .iter()
        .map(|u| {
            named_packages_query(db, project, u.file, u.ast)
                .iter()
                .filter_map(|v| at.get(v).copied())
                .collect()
        })
        .collect()
}

/// How many units the stack holds a chain of: with no more units than this,
/// the order in which they are analysed is left to what asks for them.
pub(crate) const CHAIN: usize = 64;

/// The units of [`naming_units`], each after those it names, but for those on
/// a cycle. What a unit exports can lead through each of a chain of units, and
/// one that asks for it in this order finds that of the others computed.
pub(crate) fn named_first(db: &dyn Db, project: Project) -> Vec<UnitSource> {
    let nodes = naming_units(db, project);
    let edges = naming_edges(db, project, &nodes);
    let order = components(&edges).into_iter().flatten();
    order.map(|i| nodes[i]).collect()
}

/// For each host package or package instance on a cycle of the units
/// they name, the other units of its strongly connected component.
#[salsa::tracked(returns(clone))]
pub fn naming_cycles_query(
    db: &dyn Db,
    project: Project,
) -> Arc<FastMap<UnitSource, Arc<[UnitSource]>>> {
    db.note_execution("naming cycles");
    let nodes = naming_units(db, project);
    let edges = naming_edges(db, project, &nodes);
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
pub(crate) fn components(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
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

/// The host packages, package instances and context declarations whose
/// exports or imports what a host package, package instance or context
/// declaration exports or imports can depend on, itself included when it
/// names itself, as its names are written: the units its context clause
/// names (context references expanded), and those the names of its use
/// clauses, aliases, package instantiations, interface packages, subtype
/// declarations and generic map actuals begin with. A name begins
/// with a unit when its first segment is a visible library and its second
/// the unit, or when its first segment is a unit that a use clause of the
/// package makes visible from a library. A first segment that the package
/// declares itself, from where that declaration's scope begins, is taken to
/// denote that declaration; inside the package its own simple name denotes
/// the package as declared there.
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
    // Nothing of the unit precedes its context clause. Inside the unit,
    // its own simple name denotes the unit as declared there (LRM 12.3),
    // which is no other unit and no edge. In the unit's own context clause
    // the name does not denote it yet; the index reads that clause and
    // lists the unit among its dependences (`context.deps` above), so the
    // edge is kept there whatever this says.
    let own_name = super::data::stub(db, unit).map(|s| s.name.clone());
    let declared = |n: &Name, at: Option<Place>| -> bool {
        at.is_some_and(|at| {
            own_name.as_ref() == Some(n)
                || by_name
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
            // The names of a referenced context declaration denote what is
            // visible where it is analysed: they are its own edges, which
            // the edge to it above reaches.
            if at.is_some() {
                paths.push((path, at));
            }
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
            _ => {}
        }
    }
    // Every name written in the declarations of the unit, at the place of
    // its declaration, and in the generic map of the unit itself: type
    // marks, initial values and defaults, signatures, uninstantiated units
    // and the actuals of generic maps. Each names what it begins with.
    let ex = exprs(db, Arena::Unit(unit));
    let mut todo: Vec<(ExprId, Option<Place>)> = Vec::new();
    let unit_exprs = crate::hir::decl_exprs(db, unit);
    if let Some(RegionData::Instance {
        generic_map: Some(m),
        ..
    }) = unit_exprs.regions.first()
    {
        let mut roots = Vec::new();
        actuals(m, &mut roots);
        todo.extend(roots.into_iter().map(|x| (x, None)));
    }
    // The generic map of a package header is resolved in the package, just
    // after its generic list (LRM 4.7, 12.2, 12.4): for the unit's own
    // header here, for a nested package's or a subprogram's below.
    if let Some(RegionData::GenericMap(m)) = unit_exprs.regions.first() {
        let at =
            super::walk::generic_list_ordinal(tree, crate::hir::ItemTree::ROOT).map(|o| (0, o));
        let mut roots = Vec::new();
        actuals(m, &mut roots);
        todo.extend(roots.into_iter().map(|x| (x, at)));
    }
    for (i, at) in place_of.iter().enumerate() {
        let data = ex.decl(crate::hir::DeclId(i as u32));
        if let DeclData::Package {
            uninstantiated: None,
            generic_map: Some(m),
        }
        | DeclData::Subprogram {
            uninstantiated: None,
            generic_map: Some(m),
            ..
        } = data
            && let Some(r) = tree.decls[i].region
        {
            let header = super::walk::generic_list_ordinal(tree, r)
                .map(|o| (r.0 as usize, o))
                .or(*at);
            let mut roots = Vec::new();
            actuals(m, &mut roots);
            todo.extend(roots.into_iter().map(|x| (x, header)));
            if let DeclData::Subprogram {
                result: Some(x), ..
            } = data
            {
                todo.push((*x, *at));
            }
            continue;
        }
        let mut roots = Vec::new();
        decl_roots(data, &mut roots);
        todo.extend(roots.into_iter().map(|x| (x, *at)));
    }
    while let Some((x, at)) = todo.pop() {
        if let Some(path) = name_path(&ex, x) {
            paths.push((path, at));
            continue;
        }
        let mut kids = Vec::new();
        match ex.expr(x) {
            Expr::Subtype(si) => subtype_roots(si, &mut kids),
            // A simple name as a choice may be an element name, which
            // names no unit.
            Expr::Aggregate(list) => {
                for el in list {
                    kids.push(el.value);
                    for c in el.choices.iter().flatten() {
                        if let Choice::Expr(c) = c
                            && !matches!(ex.expr(*c), Expr::Name(_))
                        {
                            kids.push(*c);
                        }
                    }
                }
            }
            e => crate::hir::expr_children(e, &mut kids),
        }
        todo.extend(kids.into_iter().map(|k| (k, at)));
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
    // Whether a use clause at `from` is in effect at `to`. A path without
    // a place is in the header of a package instance unit: its target and
    // generic map, where the use clauses of its context clause, all in the
    // root region, are in effect. A package header's generic map has the
    // place just after its generic list, where only the clauses before it
    // are (LRM 12.4).
    let in_effect = |from: Option<Place>, to: Option<Place>| match (from, to) {
        (None, _) => true,
        (Some(from), None) => from.0 == 0,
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

/// The actuals of a generic map.
fn actuals(map: &[Assoc], out: &mut Vec<ExprId>) {
    for a in map {
        if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
            out.push(x);
        }
    }
}

/// The type marks of a signature.
fn signature_roots(s: &Signature, out: &mut Vec<ExprId>) {
    out.extend(s.params.iter().copied());
    out.extend(s.result);
}

/// The expressions of a subtype indication: its type mark, resolution
/// function and constraint.
fn subtype_roots(si: &SubtypeIndication, out: &mut Vec<ExprId>) {
    out.push(si.mark);
    let mut resolutions: Vec<&Resolution> = si.resolution.iter().collect();
    while let Some(r) = resolutions.pop() {
        match r {
            Resolution::Function(x) => out.push(*x),
            Resolution::Element(r) => resolutions.push(r),
            Resolution::Record(list) => resolutions.extend(list.iter().map(|(_, r)| r)),
            Resolution::Missing => {}
        }
    }
    let mut constraints: Vec<&Constraint> = si.constraint.iter().collect();
    while let Some(c) = constraints.pop() {
        match c {
            Constraint::Range(x) => out.push(*x),
            Constraint::Array { index, element } => {
                out.extend(index.iter().flatten().copied());
                constraints.extend(element.as_deref());
            }
            Constraint::Record(list) => {
                constraints.extend(list.iter().filter_map(|(_, c)| c.as_ref()));
            }
        }
    }
}

/// The expressions a declaration writes, as the roots of its names.
pub(crate) fn decl_roots(d: &DeclData, out: &mut Vec<ExprId>) {
    match d {
        DeclData::None | DeclData::ConfigurationSpec { .. } => {}
        DeclData::Object { subtype, init } => {
            out.push(*subtype);
            out.extend(*init);
        }
        DeclData::File {
            subtype,
            open_kind,
            name,
        } => {
            out.push(*subtype);
            out.extend(*open_kind);
            out.extend(*name);
        }
        DeclData::Subtype(x) | DeclData::Mark(x) | DeclData::Parameter(x) | DeclData::Unit(x) => {
            out.push(*x)
        }
        DeclData::Type(t) => match t {
            TypeDef::Range(x) | TypeDef::Physical(x) | TypeDef::Access(x) | TypeDef::File(x) => {
                out.push(*x)
            }
            TypeDef::Array { indices, element } => {
                for i in indices {
                    let (Index::Unbounded(x) | Index::Constrained(x)) = i;
                    out.push(*x);
                }
                out.push(*element);
            }
            _ => {}
        },
        DeclData::Alias {
            subtype,
            target,
            signature,
        } => {
            out.extend(*subtype);
            out.push(*target);
            if let Some(s) = signature {
                signature_roots(s, out);
            }
        }
        DeclData::AttributeSpec { signatures, value } => {
            out.push(*value);
            for s in signatures.iter().flatten() {
                signature_roots(s, out);
            }
        }
        DeclData::Subprogram {
            result,
            uninstantiated,
            signature,
            generic_map,
        } => {
            out.extend(*result);
            out.extend(*uninstantiated);
            if let Some(s) = signature {
                signature_roots(s, out);
            }
            if let Some(m) = generic_map {
                actuals(m, out);
            }
        }
        DeclData::InterfaceSubprogram { result, default } => {
            out.extend(*result);
            out.extend(*default);
        }
        DeclData::Package {
            uninstantiated,
            generic_map,
        } => {
            out.extend(*uninstantiated);
            if let Some(m) = generic_map {
                actuals(m, out);
            }
        }
        DeclData::Group {
            template,
            constituents,
        } => {
            out.push(*template);
            out.extend(constituents.iter().copied());
        }
        DeclData::Disconnection { mark, after, .. } => {
            out.push(*mark);
            out.push(*after);
        }
    }
}
