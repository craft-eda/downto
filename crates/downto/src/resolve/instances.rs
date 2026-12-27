//! Library packages whose instances hold instances of each other.
//!
//! An instance of a package is equivalent to a generic-mapped package that
//! holds the declarations of the package and of its body (LRM 4.9), the
//! instances they declare included. When a package instantiates another one
//! that, directly or through others, instantiates the first, that text has
//! no end, so no package is equivalent to the instance. LRM 4.9 does not
//! say so of the declarations themselves, which are analysed in an order
//! LRM 13.5 allows: it is the deviation DT0916 of the strict mode table.
//! It is searched for in strict mode only.
//! A package instantiated inside itself is an error in both modes.
use super::cycles::components;
use super::data::{all_bodies, decl_target, exprs, items, unit_kind};
use super::imports::{Container, uninstantiated_unit};
use super::scope::{Frame, extended_unit};
use super::table::table;
use super::visible::{container_of, resolve_path, what};
use super::{Arena, Def, Issue, Site, unit_id};
use crate::base::FastMap;
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{DeclData, DeclId, DeclKind};
use crate::index::{Expect, FileAstId, UnitKind, UnitLookup, UnitSource, file_units, lookup_unit};
use std::sync::Arc;

/// A package instantiation in a library package or its body: where its
/// declaration stands and the package it names, itself or through aliases.
struct Instantiation {
    arena: Arena,
    decl: DeclId,
    of: Container,
}

impl Instantiation {
    /// The uninstantiated library package it names, if it names one.
    fn library(&self, db: &dyn Db) -> Option<UnitSource> {
        match self.of {
            Container::Unit(u) if uninstantiated_unit(db, u) => Some(u),
            _ => None,
        }
    }
}

/// The package instantiations in `unit` and its bodies, nested ones
/// included.
fn instantiations(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<Instantiation> {
    let mut out = Vec::new();
    let arenas =
        std::iter::once(Arena::Unit(unit)).chain(all_bodies(db, unit).into_iter().map(Arena::Body));
    for arena in arenas {
        let held = items(db, arena);
        for (i, decl) in held.tree().decls.iter().enumerate() {
            if !matches!(decl.kind, DeclKind::PackageInstance) {
                continue;
            }
            let d = DeclId(i as u32);
            let Some(path) = decl_target(db, arena, d) else {
                continue;
            };
            let Some((region, pos)) = table(db, arena).at.get(i).copied() else {
                continue;
            };
            let at = Frame::new(arena, region, pos);
            if let Some(of) =
                resolve_path(db, project, at, &path).and_then(|def| container_of(db, project, &def))
            {
                out.push(Instantiation { arena, decl: d, of });
            }
        }
    }
    out
}

/// The uninstantiated library packages that the declarations of the
/// library package at `ast` and of its body instantiate, bodies nested in
/// them included, sorted.
#[salsa::tracked(returns(clone))]
pub fn instantiated_packages_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<[UnitSource]> {
    db.note_execution("instantiated packages");
    let unit = UnitSource { file, ast };
    let body = unit_id(db, unit).and_then(|id| {
        match lookup_unit(
            db,
            project,
            id.library,
            Expect::PackageBody,
            id.primary,
            None,
        ) {
            UnitLookup::Found(_, b) => Some(b),
            _ => None,
        }
    });
    let mut out: Vec<UnitSource> = std::iter::once(unit)
        .chain(body)
        .flat_map(|u| instantiations(db, project, u))
        .filter_map(|i| i.library(db))
        .collect();
    out.sort_by_key(|u| (u.file.id(db), u.ast));
    out.dedup();
    Arc::from(out)
}

/// The library packages of the host that hold instances of packages
/// declared in each other, each with the number of its cycle. Two that are
/// not on one cycle never lead from an instance of a package of the one
/// back to it by way of the other, whatever packages are declared in them.
/// Asked for once an instance is seen through another.
#[salsa::tracked(returns(clone))]
pub fn holding_cycles_query(db: &dyn Db, project: Project) -> Arc<FastMap<UnitSource, u32>> {
    db.note_execution("holding cycles");
    let mut at: FastMap<(crate::base::Name, crate::base::Name), usize> = FastMap::default();
    let mut nodes: Vec<Vec<UnitSource>> = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for s in file_units(db, file).units() {
            if !matches!(s.kind, UnitKind::Package | UnitKind::PackageBody) {
                continue;
            }
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = unit_id(db, unit) else {
                continue;
            };
            // A package and its body are one node.
            let n = *at.entry((id.library, id.primary)).or_insert_with(|| {
                nodes.push(Vec::new());
                nodes.len() - 1
            });
            nodes[n].push(unit);
        }
    }
    let node_of: FastMap<UnitSource, usize> = nodes
        .iter()
        .enumerate()
        .flat_map(|(n, us)| us.iter().map(move |&u| (u, n)))
        .collect();
    let edges: Vec<Vec<usize>> = nodes
        .iter()
        .map(|us| {
            let mut out: Vec<usize> = us
                .iter()
                .flat_map(|&u| instantiations(db, project, u))
                .filter_map(|i| {
                    let u = match &i.of {
                        Container::Unit(u) => *u,
                        Container::Decl(k) => k.arena.unit(),
                    };
                    node_of.get(&u).copied()
                })
                .collect();
            out.sort_unstable();
            out.dedup();
            out
        })
        .collect();
    let mut out = FastMap::default();
    for (i, cycle) in components(&edges).into_iter().enumerate() {
        // One package can lead back to itself through its body, which is
        // another unit.
        if cycle.len() > 1 || edges[cycle[0]].contains(&cycle[0]) {
            for n in cycle {
                out.extend(nodes[n].iter().map(|&u| (u, i as u32)));
            }
        }
    }
    Arc::new(out)
}

/// The uninstantiated library packages of the host whose instances hold
/// instances of each other, each with the number of its cycle: two hold
/// instances of each other when they have the same one. Computed for strict
/// mode alone, once for the project.
#[salsa::tracked(returns(clone))]
pub fn instance_cycles_query(db: &dyn Db, project: Project) -> Arc<FastMap<UnitSource, u32>> {
    db.note_execution("instance cycles");
    let mut nodes: Vec<UnitSource> = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        nodes.extend(
            file_units(db, file)
                .units()
                .iter()
                .filter(|s| s.kind == UnitKind::Package)
                .map(|s| UnitSource { file, ast: s.ast })
                .filter(|u| uninstantiated_unit(db, *u)),
        );
    }
    let at: FastMap<UnitSource, usize> = nodes.iter().enumerate().map(|(i, u)| (*u, i)).collect();
    let edges: Vec<Vec<usize>> = nodes
        .iter()
        .map(|u| {
            let held = instantiated_packages_query(db, project, u.file, u.ast);
            db.note_steps("instance edges", held.len());
            held.iter().filter_map(|v| at.get(v).copied()).collect()
        })
        .collect();
    let mut out = FastMap::default();
    for (i, cycle) in components(&edges).into_iter().enumerate() {
        if cycle.len() > 1 {
            out.extend(cycle.into_iter().map(|n| (nodes[n], i as u32)));
        }
    }
    Arc::new(out)
}

/// The package instantiations in the library package or package body `unit`
/// whose instances hold instances of that package in turn (LRM 4.9): the
/// deviation DT0916.
pub(super) fn endless_instances(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<Issue> {
    let package = match unit_kind(db, unit) {
        Some(UnitKind::Package) => Some(unit),
        Some(kind @ UnitKind::PackageBody) => extended_unit(db, project, unit, kind),
        _ => None,
    };
    let Some(p) = package else {
        return Vec::new();
    };
    let cycles = instance_cycles_query(db, project);
    let Some(cycle) = cycles.get(&p) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in instantiations(db, project, unit) {
        // A package inside itself is reported in both modes, and
        // declarations that name each other are DT0211 already.
        let Some(of) = i.library(db) else { continue };
        if of == p || cycles.get(&of) != Some(cycle) || super::cycles::mutual(db, project, p, of) {
            continue;
        }
        let held = exprs(db, i.arena);
        let DeclData::Package {
            uninstantiated: Some(name),
            ..
        } = held.decl(i.decl)
        else {
            continue;
        };
        let (outer, inner) = (what(db, &Def::Unit(p)), what(db, &Def::Unit(of)));
        out.push(Issue {
            code: crate::base::strict::MUTUAL_INSTANCES,
            site: Site::Expr(i.arena, *name),
            message: format!(
                "{inner} is instantiated inside {outer}, and its instances hold instances of \
                 {outer} in turn, so no package is equivalent to this instance (LRM 4.9)"
            ),
            related: Vec::new(),
        });
    }
    out
}
