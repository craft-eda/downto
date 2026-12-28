//! The package bodies declared in declarative parts, and the packages they
//! complete (LRM 1076-2008 4.8), and the body of a subprogram (LRM 4.3).
use super::{
    Arena, Container, DeclKey, Instance, RegionSeg, Table, arena_tree, resolved, table_query,
};
use crate::base::{FastMap, Name};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    BodyId, BodyKey, DeclId, DeclKind, ItemTree, ListKind, Owner, Src, SubprogramForm,
};
use crate::index::{Expect, FileAstId, UnitKind, UnitLookup, UnitSource};
use std::collections::HashMap;
use std::sync::Arc;

/// The path of a declarative region.
pub type Path = Arc<[RegionSeg]>;

/// The package bodies declared in an arena, apart from one that is the
/// unit itself.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PackageBodies {
    /// The region path of the declarations of each, by the region and name
    /// of the package it completes, as the declaration has it.
    pub of: HashMap<(Path, Name), Path>,
    /// Those that complete a package with a generic list.
    pub generic: std::collections::HashSet<DeclId>,
}

/// The package bodies declared in an arena (LRM 4.8).
#[salsa::tracked(returns(clone))]
pub fn package_bodies_in_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<PackageBodies> {
    let u = UnitSource {
        file,
        ast: unit_ast,
    };
    let arena = match key {
        None => Arena::Unit(u),
        Some(BodyKey::Concurrent) => Arena::Body(BodyId::Concurrent(u)),
        Some(BodyKey::Process(a)) => Arena::Body(BodyId::Process(u, a)),
        Some(BodyKey::Subprogram(a)) => Arena::Body(BodyId::Subprogram(u, a)),
    };
    let tree = arena_tree(db, arena);
    let mut out = PackageBodies::default();
    if !tree
        .decls
        .iter()
        .any(|d| matches!(d.kind, DeclKind::PackageBody))
    {
        return Arc::new(out);
    }
    let mut generic: std::collections::HashSet<(Path, Name)> = Default::default();
    // The packages with a generic list of this arena and, for a library
    // package body, of the package it completes.
    let spec = match arena {
        Arena::Unit(u) => super::unit_id(db, u)
            .filter(|i| i.kind == UnitKind::PackageBody)
            .and_then(|i| {
                match crate::index::lookup_unit(
                    db,
                    project,
                    i.library,
                    Expect::PackageLike,
                    i.primary,
                    None,
                ) {
                    UnitLookup::Found(_, p) => Some(Arena::Unit(p)),
                    _ => None,
                }
            }),
        Arena::Body(_) => None,
    };
    for a in std::iter::once(arena).chain(spec) {
        let tree = arena_tree(db, a);
        let table = if a == arena {
            table_query(db, file, unit_ast, key)
        } else {
            table_query(db, a.unit().file, a.unit().ast, None)
        };
        for (i, d) in tree.decls.iter().enumerate() {
            let id = DeclId(i as u32);
            if matches!(d.kind, DeclKind::Package { generic: true })
                && let Some(k) = table.key(id)
            {
                generic.insert((spec_region(&tree, &table, id, &k.region), k.name.clone()));
            }
        }
    }
    let table = table_query(db, file, unit_ast, key);
    for (i, d) in tree.decls.iter().enumerate() {
        let id = DeclId(i as u32);
        if !matches!(d.kind, DeclKind::PackageBody) {
            continue;
        }
        let Some(k) = table.key(id) else { continue };
        let at = (spec_region(&tree, &table, id, &k.region), k.name.clone());
        if generic.contains(&at) {
            out.generic.insert(id);
        }
        let mut path = k.region.to_vec();
        path.push(RegionSeg::Decl(k.name.clone(), k.which.clone()));
        let path: Path = path.into();
        // A package that a package body declares has that body on its path,
        // and so have the packages in it: the bodies around, then packages.
        let (spec, name) = &at;
        for i in (0..spec.len()).filter(|&i| spec[i] != k.region[i]) {
            let mixed = k.region[..=i].iter().chain(&spec[i + 1..]).cloned();
            (out.of.entry((mixed.collect(), name.clone()))).or_insert_with(|| path.clone());
        }
        out.of.entry(at).or_insert(path);
    }
    Arc::new(out)
}

/// The region path of `d` with each package body that encloses it, inside
/// the arena, replaced by the package it completes, so that a body in a
/// package body declared in a declarative part matches the specification
/// in the package (LRM 4.8).
pub(crate) fn spec_region(tree: &ItemTree, table: &Table, d: DeclId, region: &Path) -> Path {
    let mut path = region.clone();
    let mut r = Some(tree.region_of_decl(d));
    let mut depth = 0;
    while let Some(id) = r
        && depth < 1024
    {
        let here = tree.region(id);
        if let Owner::Decl(o) = here.owner
            && matches!(tree.decl(o).kind, DeclKind::PackageBody)
            && let Some(body) = table.key(o)
            && let Some(package) = tree.decls.iter().enumerate().find_map(|(j, p)| {
                let k = table.key(DeclId(j as u32))?;
                (matches!(p.kind, DeclKind::Package { .. })
                    && k.name == body.name
                    && k.region == body.region)
                    .then_some(k)
            })
            && let Some(seg) = path.get(body.region.len())
            && *seg == RegionSeg::Decl(body.name.clone(), body.which.clone())
        {
            let mut v = path.to_vec();
            v[body.region.len()] = RegionSeg::Decl(package.name.clone(), package.which.clone());
            path = Arc::from(v);
        }
        r = here.parent;
        depth += 1;
    }
    path
}

/// The body of the subprogram that `key` declares, with its declaration: its
/// own, or the one that name resolution found to complete it in the same
/// declarative part, protected type body or package body (LRM 4.3, 4.8,
/// 5.6.3). Overloads whose types have the same simple names have different
/// bodies, so the names do not tell which one it is.
pub(crate) fn subprogram_body(
    db: &dyn Db,
    project: Project,
    key: &DeclKey,
) -> Option<(DeclKey, BodyId)> {
    if let Some(own) = body_of(db, key) {
        return Some((key.clone(), own));
    }
    let completing = |arena| {
        let found = completing_bodies_query(db, project, arena);
        let body = found.get(key)?;
        Some((body.clone(), body_of(db, body)?))
    };
    completing(key.arena).or_else(|| {
        let Arena::Unit(u) = key.arena else {
            return None;
        };
        let id = super::unit_id(db, u).filter(|id| id.kind == UnitKind::Package)?;
        match crate::index::lookup_unit(
            db,
            project,
            id.library.clone(),
            Expect::PackageBody,
            id.primary.clone(),
            None,
        ) {
            UnitLookup::Found(_, body) => completing(Arena::Unit(body)),
            _ => None,
        }
    })
}

/// The body that the subprogram body declaration `key` is.
fn body_of(db: &dyn Db, key: &DeclKey) -> Option<BodyId> {
    let (items, d) = super::visible::decl_of(db, key)?;
    let decl = items.tree().decl(d);
    match (&decl.kind, &decl.src) {
        (
            DeclKind::Subprogram {
                form: SubprogramForm::Body,
                ..
            },
            Src::Ast(ast),
        ) => Some(BodyId::Subprogram(key.arena.unit(), *ast)),
        _ => None,
    }
}

/// The declarations that the subprogram bodies, package bodies and protected
/// type bodies of an arena complete, each with its body.
#[salsa::tracked(returns(clone))]
pub fn completing_bodies_query(
    db: &dyn Db,
    project: Project,
    arena: Arena,
) -> Arc<FastMap<DeclKey, DeclKey>> {
    let specs = &resolved(db, project, arena).specs;
    let mut out = FastMap::default();
    for (body, spec) in specs {
        out.entry(spec.clone()).or_insert_with(|| body.clone());
    }
    Arc::new(out)
}

/// The generics of the subprogram body `body`, each with the generic at its
/// place in the list of the declaration `spec` that the body completes. Both
/// lists declare the same generics (LRM 4.10). Where one is longer, which is
/// an error reported elsewhere, its last ones have no counterpart.
pub(crate) fn generic_pairs(
    db: &dyn Db,
    body: &DeclKey,
    spec: &DeclKey,
) -> Vec<(DeclKey, DeclKey)> {
    let generics = |k: &DeclKey| {
        let (items, d) = super::visible::decl_of(db, k)?;
        let table = super::table::table(db, k.arena);
        let list = items.tree().interface_decls(d, ListKind::Generic);
        let keys = list.into_iter().map(|g| table.key(g).cloned());
        keys.collect::<Option<Vec<_>>>()
    };
    let (own, declared) = (generics(body), generics(spec));
    own.into_iter()
        .flatten()
        .zip(declared.into_iter().flatten())
        .collect()
}

/// The generics that the subprogram bodies of an arena declare again, each
/// with that of the declaration: see [`generic_pairs`].
#[salsa::tracked(returns(clone))]
pub fn declared_generics_query(
    db: &dyn Db,
    project: Project,
    arena: Arena,
) -> Arc<FastMap<DeclKey, DeclKey>> {
    let mut out = FastMap::default();
    for (body, spec) in &resolved(db, project, arena).specs {
        let kind = super::visible::decl_kind_query(db, body.arena.unit().file, body.clone());
        if matches!(kind, Some(DeclKind::Subprogram { generic: true, .. })) {
            out.extend(generic_pairs(db, body, spec));
        }
    }
    Arc::new(out)
}

/// The one identity of a declaration that typing compares: that of the
/// declaration of a subprogram for a generic its body declares again (LRM
/// 4.10), and the same for what is seen through a generic package. None where
/// that is `k` itself.
pub(crate) fn declared_generic(db: &dyn Db, project: Project, k: &DeclKey) -> Option<DeclKey> {
    if let Some(i) = &k.instance {
        let Container::Decl(package) = &i.container else {
            return None;
        };
        let package = declared_generic(db, project, package)?;
        return Some(DeclKey {
            instance: Some(Arc::new(Instance::new(Container::Decl(package), i.depth))),
            ..k.clone()
        });
    }
    // Only the region of a subprogram has a profile.
    match k.region.last() {
        Some(RegionSeg::Decl(_, which)) if !which.profile.is_empty() => {}
        _ => return None,
    }
    let generics = declared_generics_query(db, project, k.arena);
    generics.get(k).cloned()
}
