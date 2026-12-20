//! Scope chains: the declarative regions enclosing a place, innermost
//! first, each with the position up to which its declarations are visible.
//!
//! A region continues outward through its parent; a unit's root region
//! continues into the region it extends (an architecture's entity, a package
//! body's package); a body continues the process or subprogram that owns it;
//! a protected type body or nested package body also sees its declaration;
//! a block configuration sees the block it configures, then the
//! configuration.
use super::data::{body_parents, exprs, items, stub, unit_kind};
use super::table::{ItemDef, table};
use super::{Arena, Pos, ScopeId};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{
    BodyId, DeclKind, EntityAspect, EntryKind, ItemTree, Owner, RegionData, RegionId, TypeKind,
};
use crate::index::{Expect, UnitKind, UnitLookup, UnitSource, context_of, lookup_unit};

/// A region and the position up to which its entries are visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Frame {
    pub scope: ScopeId,
    pub pos: Pos,
}

impl Frame {
    pub fn new(arena: Arena, region: RegionId, pos: Pos) -> Self {
        Self {
            scope: ScopeId { arena, region },
            pos,
        }
    }
}

/// The interface-list entry ordinal of `list` in its parent region.
fn interface_ordinal(tree: &ItemTree, parent: RegionId, list: RegionId) -> u32 {
    tree.region(parent)
        .entries
        .iter()
        .find(|e| e.kind == EntryKind::Interface(list))
        .map_or(0, |e| e.ordinal)
}

/// The sub-position of an interface element for a place at `pos` of the
/// interface list itself.
fn interface_sub(pos: Pos) -> u32 {
    if pos == Pos::END {
        u32::MAX
    } else {
        (pos.0 >> 32) as u32
    }
}

/// The enclosing frames of a place, innermost first.
pub fn chain(db: &dyn Db, project: Project, start: Frame) -> Vec<Frame> {
    let mut frames = Vec::new();
    let mut cur = Some(start);
    let mut in_body = false;
    let mut guard = 0;
    while let Some(f) = cur.take() {
        guard += 1;
        if guard > 4096 {
            break;
        }
        let arena = f.scope.arena;
        let held = items(db, arena);
        let tree = held.tree();
        let Some(region) = tree.regions.get(f.scope.region.0 as usize) else {
            break;
        };
        match (&region.owner, region.parent) {
            (Owner::Interface(_), Some(p)) => {
                let k = interface_ordinal(tree, p, f.scope.region);
                cur = Some(Frame::new(arena, p, Pos::at(k, interface_sub(f.pos))));
                continue;
            }
            (Owner::Decl(d), Some(p))
                if matches!(tree.decl(*d).kind, DeclKind::Type(TypeKind::Record)) =>
            {
                cur = Some(Frame::new(arena, p, Pos::at(tree.decl(*d).ordinal, 0)));
                continue;
            }
            _ => {}
        }
        frames.push(f);
        match (&region.owner, region.parent) {
            (Owner::Decl(d), Some(p)) => {
                let decl = tree.decl(*d);
                let inclusive = match decl.kind {
                    DeclKind::Package { .. }
                    | DeclKind::PackageBody
                    | DeclKind::Type(TypeKind::Protected | TypeKind::ProtectedBody) => true,
                    DeclKind::Subprogram { .. } => in_body,
                    _ => false,
                };
                if matches!(
                    decl.kind,
                    DeclKind::PackageBody | DeclKind::Type(TypeKind::ProtectedBody)
                ) && let Some(partner) = counterpart(db, project, arena, p, *d)
                {
                    frames.push(Frame {
                        scope: partner,
                        pos: Pos::END,
                    });
                }
                in_body = false;
                let pos = if inclusive {
                    Pos::through(decl.ordinal)
                } else {
                    Pos::at(decl.ordinal, 0)
                };
                cur = Some(Frame::new(arena, p, pos));
            }
            (
                Owner::Process { .. }
                | Owner::Block { .. }
                | Owner::ForGenerate { .. }
                | Owner::Alternative { .. }
                | Owner::Loop { .. },
                Some(p),
            ) => cur = Some(Frame::new(arena, p, Pos::END)),
            (Owner::BlockConfiguration { .. } | Owner::ComponentConfiguration { .. }, _) => {
                let config_root = Frame::new(arena, ItemTree::ROOT, Pos::END);
                let target = match region.owner {
                    Owner::BlockConfiguration { .. } => configured(db, project, f.scope),
                    _ => region
                        .parent
                        .and_then(|p| configured(db, project, ScopeId { arena, region: p })),
                };
                if let Some(t) = target {
                    for frame in chain(db, project, t) {
                        if !frames.contains(&frame) {
                            frames.push(frame);
                        }
                    }
                }
                if !frames.contains(&config_root) {
                    frames.push(config_root);
                }
            }
            (Owner::Unit(kind), None) => {
                if let Arena::Unit(u) = arena
                    && let Some(primary) = extended_unit(db, project, u, *kind)
                {
                    frames.push(Frame::new(Arena::Unit(primary), ItemTree::ROOT, Pos::END));
                }
            }
            (Owner::Body, None) => {
                if let Arena::Body(b) = arena {
                    match b {
                        BodyId::Process(u, ast) => {
                            let t = items(db, Arena::Unit(u));
                            if let Some(r) = t.tree().region_of_ast(ast) {
                                cur = Some(Frame::new(Arena::Unit(u), r, Pos::END));
                            }
                        }
                        BodyId::Subprogram(u, ast) => {
                            let parent = body_parents(db, u).0.get(&ast).copied();
                            if let Some(pa) = parent {
                                let t = items(db, pa);
                                if let Some(r) = t.tree().region_of_ast(ast) {
                                    in_body = true;
                                    cur = Some(Frame::new(pa, r, Pos::END));
                                }
                            }
                        }
                        BodyId::Concurrent(u) => {
                            cur = Some(Frame::new(Arena::Unit(u), ItemTree::ROOT, Pos::END));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    frames
}

/// The primary unit whose declarative region a secondary unit extends.
pub(crate) fn extended_unit(
    db: &dyn Db,
    project: Project,
    unit: UnitSource,
    kind: UnitKind,
) -> Option<UnitSource> {
    let s = stub(db, unit)?;
    let library = unit.file.library(db);
    let (expect, name) = match kind {
        UnitKind::Architecture => {
            let t = s.target.as_ref()?;
            if t.library
                .as_ref()
                .is_some_and(|l| l.as_str() != "work" && *l != library)
            {
                return None;
            }
            (Expect::Entity, t.name.clone())
        }
        UnitKind::PackageBody => (Expect::Package, s.name.clone()),
        _ => return None,
    };
    match lookup_unit(db, project, library, expect, name, None) {
        UnitLookup::Found(_, source) => Some(source),
        _ => None,
    }
}

/// The region of the protected type or package declaration that a
/// protected type body or package body declared by `body` completes.
fn counterpart(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    parent: RegionId,
    body: crate::hir::DeclId,
) -> Option<ScopeId> {
    let items_here = items(db, arena);
    let tree = items_here.tree();
    let decl = tree.decl(body);
    let name = decl.name.clone()?;
    let wanted = |k: &DeclKind| match decl.kind {
        DeclKind::PackageBody => matches!(k, DeclKind::Package { .. }),
        _ => matches!(k, DeclKind::Type(TypeKind::Protected)),
    };
    let find = |arena: Arena, region: RegionId, before: Pos| -> Option<ScopeId> {
        let items = items(db, arena);
        let t = table(db, arena);
        let lookup = t.lookup.get(region.0 as usize).copied().unwrap_or(region);
        t.region(lookup).names.get(&name)?.iter().find_map(|item| {
            let ItemDef::Decl(d) = item.def else {
                return None;
            };
            let found = items.tree().decl(d);
            (item.pos < before && wanted(&found.kind)).then_some(())?;
            Some(ScopeId {
                arena,
                region: found.region?,
            })
        })
    };
    if let Some(s) = find(arena, parent, Pos::at(decl.ordinal, 0)) {
        return Some(s);
    }
    // A body in a package body completes a declaration in the package.
    if parent == ItemTree::ROOT
        && let Arena::Unit(u) = arena
        && unit_kind(db, u) == Some(UnitKind::PackageBody)
        && let Some(p) = extended_unit(db, project, u, UnitKind::PackageBody)
    {
        return find(Arena::Unit(p), ItemTree::ROOT, Pos::END);
    }
    None
}

/// The frame of the block a block configuration configures, with the
/// configuration's own scope excluded.
pub(crate) fn configured(db: &dyn Db, project: Project, scope: ScopeId) -> Option<Frame> {
    let Arena::Unit(unit) = scope.arena else {
        return None;
    };
    let items_here = items(db, scope.arena);
    let tree = items_here.tree();
    let region = tree.regions.get(scope.region.0 as usize)?;
    let Owner::BlockConfiguration { name, .. } = &region.owner else {
        return None;
    };
    let name = name.clone()?;
    let parent = region.parent?;
    let parent_owner = &tree.region(parent).owner;
    match parent_owner {
        Owner::Unit(UnitKind::Configuration) => {
            let entity = context_of(db, project, unit).target.clone()?;
            architecture(db, project, &entity.library, &entity.primary, &name)
        }
        Owner::BlockConfiguration { .. } => {
            let outer = configured(
                db,
                project,
                ScopeId {
                    arena: scope.arena,
                    region: parent,
                },
            )?;
            let ex = exprs(db, scope.arena);
            let index = match ex.region(scope.region) {
                RegionData::BlockConfiguration { index: Some(e) } => match ex.expr(*e) {
                    crate::hir::Expr::Name(n) => Some(n.clone()),
                    _ => None,
                },
                _ => None,
            };
            label_region(db, outer, &name, index.as_ref())
        }
        Owner::ComponentConfiguration { .. } => {
            let ex = exprs(db, scope.arena);
            let RegionData::ComponentConfiguration {
                binding: Some(binding),
                ..
            } = ex.region(parent)
            else {
                return None;
            };
            let Some(EntityAspect::Entity { name: e, .. }) = binding.aspect.as_ref() else {
                return None;
            };
            let path = super::data::name_path(&ex, *e)?;
            let (library, entity) = match path.as_slice() {
                [lib, e] if lib.as_str() == "work" => (unit.file.library(db), e.clone()),
                [lib, e] => (lib.clone(), e.clone()),
                [e] => (unit.file.library(db), e.clone()),
                _ => return None,
            };
            architecture(db, project, &library, &entity, &name)
        }
        _ => None,
    }
}

fn architecture(
    db: &dyn Db,
    project: Project,
    library: &Name,
    entity: &Name,
    arch: &Name,
) -> Option<Frame> {
    match lookup_unit(
        db,
        project,
        library.clone(),
        Expect::Architecture,
        entity.clone(),
        Some(arch.clone()),
    ) {
        UnitLookup::Found(_, source) => {
            Some(Frame::new(Arena::Unit(source), ItemTree::ROOT, Pos::END))
        }
        _ => None,
    }
}

/// The label declaration named `label` immediately within the block of
/// `outer`, with its item tree.
pub(crate) fn label_decl(
    db: &dyn Db,
    outer: Frame,
    label: &Name,
) -> Option<(super::data::Items, crate::hir::DeclId, RegionId)> {
    let arena = outer.scope.arena;
    let items = items(db, arena);
    let t = table(db, arena);
    let lookup = t.lookup.get(outer.scope.region.0 as usize).copied()?;
    let d = t
        .region(lookup)
        .names
        .get(label)?
        .iter()
        .find_map(|i| match i.def {
            ItemDef::Decl(d) if matches!(items.tree().decl(d).kind, DeclKind::Label(_)) => Some(d),
            _ => None,
        })?;
    Some((items, d, lookup))
}

/// The alternatives of the if or case generate statement labelled `label`
/// immediately within the block of `outer`, as regions with their
/// alternative labels. None when no such generate statement exists.
pub(crate) fn alternatives_of(
    db: &dyn Db,
    outer: Frame,
    label: &Name,
) -> Option<Vec<(RegionId, Option<Name>)>> {
    let (items, d, lookup) = label_decl(db, outer, label)?;
    let tree = items.tree();
    let crate::hir::Src::Ast(ast) = tree.decl(d).src else {
        return None;
    };
    let unit = outer.scope.arena.unit();
    let all = super::data::alternatives(db, unit);
    let alts = all.0.get(&ast)?;
    Some(
        tree.children(lookup)
            .filter_map(|r| match &tree.region(r).owner {
                Owner::Alternative { ast, label } if alts.contains(ast) => Some((r, label.clone())),
                _ => None,
            })
            .collect(),
    )
}

/// The region of the block or generate statement labelled `label`
/// immediately within the block of `outer`. For an if or case generate,
/// the alternative labelled `alternative`, or the first one.
pub(crate) fn label_region(
    db: &dyn Db,
    outer: Frame,
    label: &Name,
    alternative: Option<&Name>,
) -> Option<Frame> {
    let arena = outer.scope.arena;
    if let Some(alts) = alternatives_of(db, outer, label) {
        let found = match alternative {
            Some(a) => alts.iter().find(|(_, l)| l.as_ref() == Some(a)),
            None => alts.first(),
        };
        return found.map(|(r, _)| Frame::new(arena, *r, Pos::END));
    }
    let (items, d, _) = label_decl(db, outer, label)?;
    let tree = items.tree();
    let crate::hir::Src::Ast(ast) = tree.decl(d).src else {
        return None;
    };
    tree.region_of_ast(ast)
        .map(|r| Frame::new(arena, r, Pos::END))
}
