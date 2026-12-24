//! Library packages whose instances hold instances of each other.
//!
//! An instance of a package is equivalent to a generic-mapped package that
//! holds the declarations of the package and of its body (LRM 4.9), the
//! instances they declare included. When a package instantiates another one
//! that, directly or through others, instantiates the first, that text has
//! no end, so no package is equivalent to the instance. LRM 4.9 does not
//! say so of the declarations themselves, which are analysed in an order
//! LRM 13.5 allows: it is the deviation DT0916 of the strict mode table.
//! A package instantiated inside itself is an error in both modes.
use super::data::{all_bodies, decl_target, items};
use super::imports::{Container, uninstantiated_unit};
use super::scope::Frame;
use super::table::table;
use super::visible::{container_of, resolve_path};
use super::{Arena, unit_id};
use crate::base::FastSet;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{DeclId, DeclKind};
use crate::index::{Expect, FileAstId, UnitLookup, UnitSource, lookup_unit};
use std::sync::Arc;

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
    let mut out: Vec<UnitSource> = Vec::new();
    for u in std::iter::once(unit).chain(body) {
        let arenas =
            std::iter::once(Arena::Unit(u)).chain(all_bodies(db, u).into_iter().map(Arena::Body));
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
                if let Some(Container::Unit(p)) = resolve_path(db, project, at, &path)
                    .and_then(|def| container_of(db, project, &def))
                    && uninstantiated_unit(db, p)
                {
                    out.push(p);
                }
            }
        }
    }
    out.sort_by_key(|u| (u.file.id(db), u.ast));
    out.dedup();
    Arc::from(out)
}

/// Whether an instance of the library package `from` holds, at any depth of
/// instances, an instance of the library package `to`.
#[salsa::tracked(returns(copy))]
pub fn instance_holds_query(
    db: &dyn Db,
    project: Project,
    from_file: SourceFile,
    from_ast: FileAstId,
    to_file: SourceFile,
    to_ast: FileAstId,
) -> bool {
    db.note_execution("instance holds");
    let to = UnitSource {
        file: to_file,
        ast: to_ast,
    };
    let from = UnitSource {
        file: from_file,
        ast: from_ast,
    };
    let mut seen: FastSet<UnitSource> = FastSet::default();
    let mut todo = vec![from];
    while let Some(u) = todo.pop() {
        for &p in instantiated_packages_query(db, project, u.file, u.ast).iter() {
            if p == to {
                return true;
            }
            if seen.insert(p) {
                todo.push(p);
            }
        }
    }
    false
}
