//! The body that executes a call of a declared subprogram.
use super::Gap;
use crate::base::Name;
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{self, BodyId, BodyKey, DeclKind, ItemTree, Owner, SubprogramForm, TypeKind};
use crate::index::{Expect, FileAstId, UnitKind, UnitLookup};
use crate::resolve::{Arena, DeclKey, RegionSeg};
use std::collections::HashMap;
use std::sync::Arc;

/// The body a call executes.
pub type Callee = Result<BodyId, Gap>;

/// The body that executes calls of the subprogram `key` declares: its own
/// body, or the body that completes it in the same declarative part or in
/// the package body of its package (LRM 4.3, 4.8). Calls that static
/// evaluation does not interpret say why: a subprogram seen through a
/// package instance, an instance or uninstantiated subprogram, or a
/// generic subprogram (EV-5); a method of a protected type; a subprogram
/// of STD, whose bodies are implementation-defined (LRM 16.3 to 16.5); an
/// alias; a subprogram whose body is not found.
pub fn callee(db: &dyn Db, project: Project, key: &DeclKey) -> Callee {
    if key.instance.is_some() {
        return Err(Gap::Instance);
    }
    let unit = key.arena.unit();
    match crate::resolve::decl_kind_query(db, unit.file, key.clone()) {
        Some(DeclKind::Subprogram {
            form: SubprogramForm::Instance,
            ..
        })
        | Some(DeclKind::Subprogram { generic: true, .. })
        | Some(DeclKind::InterfaceSubprogram { .. }) => return Err(Gap::Instance),
        Some(DeclKind::Alias { .. }) => return Err(Gap::Alias),
        Some(DeclKind::Subprogram { .. }) => {}
        _ => return Err(Gap::Call),
    }
    if matches!(unit.file.origin(db), Origin::Bundled(_))
        && crate::resolve::unit_id(db, unit).is_some_and(|id| id.library.as_str() == "std")
    {
        return Err(Gap::Call);
    }
    if in_protected(db, key) {
        return Err(Gap::Protected);
    }
    subprogram_body_query(db, project, key.clone()).ok_or(Gap::Call)
}

/// Whether the declaration lies in a protected type declaration or body.
fn in_protected(db: &dyn Db, key: &DeclKey) -> bool {
    let tree = arena_tree(db, key.arena);
    let (file, ast, k) = split(key.arena);
    let table = crate::resolve::table_query(db, file, ast, k);
    let Some(d) = table.find(key) else {
        return false;
    };
    let mut r = Some(tree.region_of_decl(d));
    let mut depth = 0;
    while let Some(id) = r
        && depth < 1024
    {
        let region = tree.region(id);
        if let Owner::Decl(o) = region.owner
            && matches!(
                tree.decl(o).kind,
                DeclKind::Type(TypeKind::Protected | TypeKind::ProtectedBody)
            )
        {
            return true;
        }
        r = region.parent;
        depth += 1;
    }
    false
}

#[salsa::tracked(returns(clone), cycle_result = body_cycle)]
pub fn subprogram_body_query(db: &dyn Db, project: Project, key: DeclKey) -> Option<BodyId> {
    let _ = project;
    let mut arenas = vec![key.arena];
    if let Arena::Unit(u) = key.arena
        && let Some(id) = crate::resolve::unit_id(db, u)
        && id.kind == UnitKind::Package
        && let UnitLookup::Found(_, body) = crate::index::lookup_unit(
            db,
            project,
            id.library.clone(),
            Expect::PackageBody,
            id.primary.clone(),
            None,
        )
    {
        arenas.push(Arena::Unit(body));
    }
    let wanted = (
        key.region.clone(),
        key.name.clone(),
        key.which.profile.clone(),
    );
    arenas.into_iter().find_map(|arena| {
        let (file, ast, k) = split(arena);
        subprogram_bodies_query(db, file, ast, k)
            .get(&wanted)
            .copied()
    })
}

fn body_cycle(_db: &dyn Db, _id: salsa::Id, _project: Project, _key: DeclKey) -> Option<BodyId> {
    None
}

type BodyAt = (Arc<[RegionSeg]>, Name, Arc<str>);

/// The subprogram bodies declared in an arena, by region, designator and
/// profile; a body that completes a specification shares all three.
#[salsa::tracked(returns(clone))]
pub fn subprogram_bodies_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<HashMap<BodyAt, BodyId>> {
    let arena = join(file, unit_ast, key);
    let tree = arena_tree(db, arena);
    let table = crate::resolve::table_query(db, file, unit_ast, key);
    let mut out = HashMap::new();
    for (i, decl) in tree.decls.iter().enumerate() {
        let d = hir::DeclId(i as u32);
        let (
            DeclKind::Subprogram {
                form: SubprogramForm::Body,
                ..
            },
            hir::Src::Ast(ast),
        ) = (&decl.kind, &decl.src)
        else {
            continue;
        };
        let Some(found) = table.key(d) else {
            continue;
        };
        let id = BodyId::Subprogram(arena.unit(), *ast);
        let scope = hir::body_scope(db, id);
        let parent = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
        if parent == arena && scope.decl == Some(d) {
            out.entry((
                spec_region(&tree, &table, d, &found.region),
                found.name.clone(),
                found.which.profile.clone(),
            ))
            .or_insert(id);
        }
    }
    Arc::new(out)
}

/// Full constant declarations by the region and name of the constant each
/// completes.
type FullConstants = HashMap<(Arc<[RegionSeg]>, Name), hir::DeclId>;

/// The full constant declarations of the package bodies in an arena, by
/// the region and name of the deferred constant each completes (LRM 4.8).
#[salsa::tracked(returns(clone))]
pub fn full_constants_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<FullConstants> {
    let arena = join(file, unit_ast, key);
    let tree = arena_tree(db, arena);
    let table = crate::resolve::table_query(db, file, unit_ast, key);
    let unit_body = matches!(arena, Arena::Unit(u)
        if crate::resolve::unit_id(db, u).is_some_and(|i| i.kind == UnitKind::PackageBody));
    let mut out = HashMap::new();
    for (i, decl) in tree.decls.iter().enumerate() {
        let d = hir::DeclId(i as u32);
        if !matches!(decl.kind, DeclKind::Constant { deferred: false }) {
            continue;
        }
        let r = tree.region_of_decl(d);
        let in_body = match tree.region(r).owner {
            Owner::Decl(o) => matches!(tree.decl(o).kind, DeclKind::PackageBody),
            _ => unit_body && r == ItemTree::ROOT,
        };
        if in_body && let Some(k) = table.key(d) {
            out.entry((spec_region(&tree, &table, d, &k.region), k.name.clone()))
                .or_insert(d);
        }
    }
    Arc::new(out)
}

/// The region path of `d` with each package body that encloses it, inside
/// the arena, replaced by the package it completes, so that a body in a
/// package body declared in a declarative part matches the specification
/// in the package (LRM 4.8).
fn spec_region(
    tree: &ItemTree,
    table: &crate::resolve::Table,
    d: hir::DeclId,
    region: &Arc<[RegionSeg]>,
) -> Arc<[RegionSeg]> {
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
                let k = table.key(hir::DeclId(j as u32))?;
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

/// The generics a subprogram body that completes the declaration `key`
/// declares again (LRM 4.10), each with the generic of the declaration in
/// the same position. Empty when the body is the declaration, or when the
/// two lists differ in length.
pub fn body_generics(db: &dyn Db, project: Project, key: &DeclKey) -> Vec<(DeclKey, DeclKey)> {
    let Some(body) = subprogram_body_query(db, project, key.clone()) else {
        return Vec::new();
    };
    let scope = hir::body_scope(db, body);
    let arena = scope.parent.map_or(Arena::Unit(body.unit()), Arena::Body);
    let Some(bd) = scope.decl else {
        return Vec::new();
    };
    let generics = |arena: Arena, d: hir::DeclId| {
        let (file, ast, k) = split(arena);
        let table = crate::resolve::table_query(db, file, ast, k);
        arena_tree(db, arena)
            .interface_decls(d, hir::ListKind::Generic)
            .into_iter()
            .map(|g| table.key(g).cloned())
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default()
    };
    let (file, ast, k) = split(key.arena);
    let Some(sd) = crate::resolve::table_query(db, file, ast, k).find(key) else {
        return Vec::new();
    };
    if arena == key.arena && sd == bd {
        return Vec::new();
    }
    let (own, spec) = (generics(arena, bd), generics(key.arena, sd));
    if own.len() != spec.len() {
        return Vec::new();
    }
    own.into_iter().zip(spec).collect()
}

pub(super) fn arena_tree(db: &dyn Db, arena: Arena) -> Arc<ItemTree> {
    match arena {
        Arena::Unit(u) => hir::item_tree(db, u),
        Arena::Body(b) => Arc::new(hir::body(db, b).locals.clone()),
    }
}

pub(super) fn split(arena: Arena) -> (SourceFile, FileAstId, Option<BodyKey>) {
    crate::infer::split(arena)
}

fn join(file: SourceFile, unit: FileAstId, key: Option<BodyKey>) -> Arena {
    let u = crate::index::UnitSource { file, ast: unit };
    match key {
        None => Arena::Unit(u),
        Some(BodyKey::Concurrent) => Arena::Body(BodyId::Concurrent(u)),
        Some(BodyKey::Process(a)) => Arena::Body(BodyId::Process(u, a)),
        Some(BodyKey::Subprogram(a)) => Arena::Body(BodyId::Subprogram(u, a)),
    }
}

/// The body of the method `key` of a protected type: the subprogram body
/// in the protected type body that completes it (LRM 5.6.3).
pub fn method(db: &dyn Db, project: Project, key: &DeclKey) -> Option<BodyId> {
    if key.instance.is_some() || !in_protected(db, key) {
        return None;
    }
    subprogram_body_query(db, project, key.clone())
}

/// The arena and declaration of the protected type body that completes
/// the protected type declaration `key` (LRM 5.6.3): in the same
/// declarative region, or in the package body of the package that
/// declares the type.
pub fn protected_body(
    db: &dyn Db,
    project: Project,
    key: &DeclKey,
) -> Option<(Arena, hir::DeclId)> {
    if key.instance.is_some() {
        return None;
    }
    let mut arenas = vec![key.arena];
    if let Arena::Unit(u) = key.arena
        && let Some(id) = crate::resolve::unit_id(db, u)
        && id.kind == UnitKind::Package
        && let UnitLookup::Found(_, body) = crate::index::lookup_unit(
            db,
            project,
            id.library.clone(),
            Expect::PackageBody,
            id.primary.clone(),
            None,
        )
    {
        arenas.push(Arena::Unit(body));
    }
    arenas.into_iter().find_map(|arena| {
        let resolved = crate::resolve::resolved(db, project, arena);
        let (b, _) = resolved.specs.iter().find(|(_, spec)| spec == key)?;
        let (file, ast, k) = split(arena);
        let table = crate::resolve::table_query(db, file, ast, k);
        Some((arena, table.find(b)?))
    })
}
