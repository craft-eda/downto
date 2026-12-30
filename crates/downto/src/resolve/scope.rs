//! Scope chains: the declarative regions enclosing a place, innermost
//! first, each with the position up to which its declarations are visible.
//!
//! A region continues outward through its parent; a unit's root region
//! continues into the region it extends (an architecture's entity, a package
//! body's package); a body continues the process or subprogram that owns it;
//! a protected type body or nested package body also sees its declaration;
//! a block configuration sees the block it configures, then the
//! configuration.
use super::data::{Held, exprs, items, stub};
use super::table::{ItemDef, table};
use super::{Arena, Pos, ScopeId};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{
    self, BodyId, DeclKind, EntityAspect, ItemTree, Owner, RegionData, RegionId, TypeKind,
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
pub(super) fn interface_ordinal(tree: &ItemTree, list: RegionId) -> u32 {
    tree.interface_ordinal(list).unwrap_or(0)
}

/// The sub-position of an interface element for a place at `pos` of the
/// interface list itself.
pub(super) fn interface_sub(pos: Pos) -> u32 {
    if pos == Pos::END {
        u32::MAX
    } else {
        (pos.0 >> 32) as u32
    }
}

/// The enclosing frames of a place, innermost first.
///
/// In the block configuration of an external block, or in one of its
/// items, these are the frames the text gives the place ([`text_chain`]),
/// so that no lookup there sees the declarations of the blocks the
/// enclosing block configurations configure (LRM 3.4.2). Those frames are
/// reachable from such a place only through [`fallback_frames`], for the
/// deviation DT0908.
pub fn chain(db: &dyn Db, project: Project, start: Frame) -> Vec<Frame> {
    let mut slot = None;
    let text = external_in(
        Held::of(db, &mut slot, start.scope.arena),
        start.scope.region,
    )
    .then_some(false);
    walk_chain_with(db, project, start, text, &mut slot)
}

/// The frames that name resolution searched before the text was followed,
/// for a place in the block configuration of an external block: those of
/// [`text_chain`] with the blocks that enclosing block configurations
/// configure. `None` elsewhere, where [`chain`] gives them already.
///
/// This is the only way to them from such a place. A caller searches them
/// for a name only when the frames of [`chain`] give it no candidate at
/// all, and then the name is the deviation DT0908.
pub(crate) fn fallback_frames(db: &dyn Db, project: Project, at: Frame) -> Option<Vec<Frame>> {
    in_external_configuration(db, at.scope).then(|| walk_chain(db, project, at, None))
}

/// The enclosing frames of a place in a configuration declaration as the
/// text gives them (LRM 3.4.2): the scope and visibility of a declaration
/// at the end of the declarative part of a configured block extend to the
/// configuration items of its block configuration, except into the block
/// configurations of external blocks, which only component configurations
/// hold. Above such a block configuration, and above every one when
/// `outside` says that the place lies in an implicit block configuration
/// of an external block, the frames of the configured blocks are left
/// out, as [`chain`] leaves them out there; [`fallback_frames`] keeps
/// them, and a name that only they make visible is the deviation DT0908.
pub(crate) fn text_chain(db: &dyn Db, project: Project, start: Frame, outside: bool) -> Vec<Frame> {
    walk_chain(db, project, start, Some(outside))
}

/// Whether `scope` lies in the block configuration of an external block,
/// which only a component configuration holds, or in one of its items:
/// where [`text_chain`] and [`chain`] differ.
pub(crate) fn in_external_configuration(db: &dyn Db, scope: ScopeId) -> bool {
    external_in(&Held::new(db, scope.arena), scope.region)
}

/// [`in_external_configuration`] for a region of an arena at hand.
pub(crate) fn external_in(held: &Held, region: RegionId) -> bool {
    matches!(held.arena, Arena::Unit(_)) && external_region(held.tree(), region)
}

/// [`in_external_configuration`] for a region of a unit's item tree.
pub(crate) fn external_region(tree: &ItemTree, region: RegionId) -> bool {
    let mut r = Some(region);
    while let Some(cur) = r {
        let Some(region) = tree.regions.get(cur.0 as usize) else {
            return false;
        };
        if matches!(region.owner, Owner::BlockConfiguration { .. })
            && region.parent.is_some_and(|p| {
                matches!(tree.region(p).owner, Owner::ComponentConfiguration { .. })
            })
        {
            return true;
        }
        r = region.parent;
    }
    false
}

/// The frames of [`chain`], or of [`text_chain`] when `text` is given.
fn walk_chain(db: &dyn Db, project: Project, start: Frame, text: Option<bool>) -> Vec<Frame> {
    walk_chain_with(db, project, start, text, &mut None)
}

/// [`walk_chain`] with the arena last read held in `slot`.
fn walk_chain_with<'a>(
    db: &'a dyn Db,
    project: Project,
    start: Frame,
    mut text: Option<bool>,
    slot: &mut Option<Held<'a>>,
) -> Vec<Frame> {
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
        let held = Held::of(db, slot, arena);
        let tree = held.tree();
        let Some(region) = tree.regions.get(f.scope.region.0 as usize) else {
            break;
        };
        match (&region.owner, region.parent) {
            (Owner::Interface(_), Some(p)) => {
                let k = interface_ordinal(tree, f.scope.region);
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
            // A block configuration sees the block it configures, then its
            // own enclosing configuration items; a component configuration
            // sees through its enclosing block configuration.
            (Owner::BlockConfiguration { .. }, _) => {
                let extends = text != Some(true);
                if text.is_some()
                    && region.parent.is_some_and(|p| {
                        matches!(tree.region(p).owner, Owner::ComponentConfiguration { .. })
                    })
                {
                    text = Some(true);
                }
                if extends && let Some(t) = configured(db, project, f.scope) {
                    for frame in chain(db, project, t) {
                        if !frames.contains(&frame) {
                            frames.push(frame);
                        }
                    }
                }
                cur = region.parent.map(|p| Frame::new(arena, p, Pos::END));
            }
            (Owner::ComponentConfiguration { .. }, Some(p)) => {
                cur = Some(Frame::new(arena, p, Pos::END));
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
                    let scope = hir::body_scope(db, b);
                    let u = b.unit();
                    let pa = scope.parent.map_or(Arena::Unit(u), Arena::Body);
                    let t = items(db, pa);
                    match (b, scope.decl) {
                        (BodyId::Process(_, ast), Some(_)) => {
                            let r = t.tree().region_of_ast(ast).unwrap_or(scope.region);
                            cur = Some(Frame::new(pa, r, Pos::END));
                        }
                        (BodyId::Subprogram(..), Some(d)) => {
                            if let Some(r) = t.tree().decl(d).region {
                                in_body = true;
                                cur = Some(Frame::new(pa, r, Pos::END));
                            }
                        }
                        _ => cur = Some(Frame::new(pa, scope.region, Pos::END)),
                    }
                }
            }
            _ => {}
        }
    }
    frames
}

/// The path of named regions from the root of `arena` to `region`, as
/// declaration keys hold it.
pub fn region_path(
    db: &dyn Db,
    arena: Arena,
    region: RegionId,
) -> std::sync::Arc<[super::RegionSeg]> {
    table(db, arena)
        .region_paths
        .get(region.0 as usize)
        .cloned()
        .unwrap_or_else(|| std::sync::Arc::from(Vec::new()))
}

/// Where the local declarations of a body continue: the arena and region
/// that enclose them, as scope chains link them. None for a unit and for
/// the concurrent statement part, whose declarations are the unit's.
pub fn body_parent(db: &dyn Db, arena: Arena) -> Option<(Arena, RegionId)> {
    let Arena::Body(b) = arena else {
        return None;
    };
    let scope = hir::body_scope(db, b);
    let u = b.unit();
    let parent = scope.parent.map_or(Arena::Unit(u), Arena::Body);
    let tree = items(db, parent);
    let region = match (b, scope.decl) {
        (BodyId::Concurrent(_), _) => return None,
        (BodyId::Process(_, ast), Some(_)) => {
            tree.tree().region_of_ast(ast).unwrap_or(scope.region)
        }
        (BodyId::Subprogram(..), Some(d)) => tree.tree().decl(d).region.unwrap_or(scope.region),
        _ => scope.region,
    };
    Some((parent, region))
}

/// How deeply the root of an arena is nested: zero for a unit, and for a
/// body one more than the depth of the region its declarations continue.
pub fn arena_depth(db: &dyn Db, arena: Arena) -> u32 {
    let mut depth = 0;
    let mut arena = arena;
    for _ in 0..256 {
        let Some((parent, region)) = body_parent(db, arena) else {
            break;
        };
        depth += region_path(db, parent, region).len() as u32 + 1;
        arena = parent;
    }
    depth
}

/// How deeply `region` of `arena` is nested, as [`decl_depth`] counts.
pub(crate) fn region_depth(db: &dyn Db, arena: Arena, region: RegionId) -> u32 {
    arena_depth(db, arena) + region_path(db, arena, region).len() as u32
}

/// How deeply the region declaring `key` is nested: the depth of its
/// arena and its region path. A declaration of a deeper region hides a
/// homograph of an enclosing one (LRM 12.3); an architecture or package
/// body shares the depth of its primary unit.
pub fn decl_depth(db: &dyn Db, key: &super::DeclKey) -> u32 {
    arena_depth(db, key.arena) + key.region.len() as u32
}

/// The arenas and region paths around a place, innermost first, through
/// the bodies that enclose it to the unit.
pub fn enclosing(db: &dyn Db, scope: ScopeId) -> Vec<(Arena, std::sync::Arc<[super::RegionSeg]>)> {
    let mut out = vec![(scope.arena, region_path(db, scope.arena, scope.region))];
    let mut arena = scope.arena;
    while let Some((parent, region)) = body_parent(db, arena) {
        if out.len() > 256 {
            break;
        }
        out.push((parent, region_path(db, parent, region)));
        arena = parent;
    }
    if let Arena::Body(BodyId::Concurrent(u)) = arena {
        out.push((Arena::Unit(u), std::sync::Arc::from(Vec::new())));
    }
    out
}

/// Whether `unit` is a secondary unit of `primary`: an architecture of the
/// entity or the body of the package.
pub fn extends(db: &dyn Db, unit: UnitSource, primary: UnitSource) -> bool {
    let (Some(a), Some(b)) = (super::unit_id(db, unit), super::unit_id(db, primary)) else {
        return false;
    };
    (a.secondary.is_some() || a.kind == UnitKind::PackageBody)
        && a.library == b.library
        && a.primary == b.primary
        && b.secondary.is_none()
        && b.kind != UnitKind::PackageBody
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
/// protected type body or package body declared by `body` completes: the
/// one of its name before it in its own region `parent`, or in the region
/// that `parent` continues, at any depth of nesting (LRM 4.8, 12.1).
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
    let region = tree.region(parent);
    match (&region.owner, region.parent) {
        // A nested package body continues its package.
        (Owner::Decl(outer), Some(p))
            if matches!(tree.decl(*outer).kind, DeclKind::PackageBody) =>
        {
            let s = counterpart(db, project, arena, p, *outer)?;
            find(s.arena, s.region, Pos::END)
        }
        // A package body continues its package, and an architecture its
        // entity: one declarative region. The body of a protected type
        // that the entity declares is misplaced in an architecture, which
        // is reported once at the declaration (DT0220), not again at the
        // names of the declaration used in the body.
        (Owner::Unit(kind @ (UnitKind::PackageBody | UnitKind::Architecture)), None) => {
            let Arena::Unit(u) = arena else { return None };
            let p = extended_unit(db, project, u, *kind)?;
            find(Arena::Unit(p), ItemTree::ROOT, Pos::END)
        }
        _ => None,
    }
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
            let entity = cc_entity(db, project, scope.arena, parent)?;
            let id = super::unit_id(db, entity)?;
            architecture(db, project, &id.library, &id.primary, &name)
        }
        _ => None,
    }
}

/// The entity the component configuration `comp_config` of `arena` binds
/// its instances to, whose architecture a block configuration nested in it
/// names (LRM 3.4.2, 3.4.3): that of its entity aspect, or, without one,
/// that of the configuration specification of the configured block or of
/// the default binding indication (7.3.1, 7.3.2.1, 7.3.3). None for a
/// configuration or `open`, whose instances are not fully bound (7.3.2.2),
/// which elaboration reports, and when the entity is not found.
pub(crate) fn cc_entity(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    comp_config: RegionId,
) -> Option<UnitSource> {
    let Arena::Unit(unit) = arena else {
        return None;
    };
    let held = items(db, arena);
    let tree = held.tree();
    let ex = exprs(db, arena);
    let RegionData::ComponentConfiguration { binding, .. } = ex.region(comp_config) else {
        return None;
    };
    match binding.as_ref().and_then(|b| b.aspect.as_ref()) {
        Some(EntityAspect::Entity { name: e, .. }) => {
            let path = super::data::name_path(&ex, *e)?;
            let (library, entity) = match path.as_slice() {
                [lib, e] if lib.as_str() == "work" => (unit.file.library(db), e.clone()),
                [lib, e] => (lib.clone(), e.clone()),
                [e] => (unit.file.library(db), e.clone()),
                _ => return None,
            };
            match lookup_unit(db, project, library, Expect::Entity, entity, None) {
                UnitLookup::Found(_, source) => Some(source),
                _ => None,
            }
        }
        Some(_) => None,
        None => {
            let grand = tree.region(comp_config).parent?;
            let block = configured(
                db,
                project,
                ScopeId {
                    arena,
                    region: grand,
                },
            )?;
            super::bound::configuration_entity(db, project, arena, comp_config, block, false)
        }
    }
}

/// The entity of the primary binding indication of the instances of the
/// component configuration `comp_config` of `arena`, which has no entity
/// aspect of its own, so that its binding indication is incremental and
/// associates the formals of that entity (LRM 7.3.2.1): the entity of the
/// configuration specification of the configured block that applies, or
/// the one the configuration it names configures. None without one.
pub(crate) fn primary_entity(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    comp_config: RegionId,
) -> Option<UnitSource> {
    let held = items(db, arena);
    let tree = held.tree();
    let grand = tree.region(comp_config).parent?;
    let block = configured(
        db,
        project,
        ScopeId {
            arena,
            region: grand,
        },
    )?;
    super::bound::configuration_entity(db, project, arena, comp_config, block, true)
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
    let mut alts: Vec<(u32, RegionId, Option<Name>)> = tree
        .children(lookup)
        .filter_map(|r| match (&tree.region(r).owner, tree.alternative(r)) {
            (Owner::Alternative { label, .. }, Some(a)) if a.statement == ast => {
                Some((a.position, r, label.clone()))
            }
            _ => None,
        })
        .collect();
    if alts.is_empty() {
        return None;
    }
    alts.sort_by_key(|(p, _, _)| *p);
    Some(alts.into_iter().map(|(_, r, l)| (r, l)).collect())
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

/// Whether a specification at `from` stands immediately within the
/// declarative part of `region` in `arena`, where the name table places a
/// declaration (LRM 7.1, 7.2). The declarative part of a subprogram body
/// is that of the subprogram, where the table places its parameters.
pub fn same_part(
    db: &dyn Db,
    project: Project,
    from: Frame,
    arena: Arena,
    region: RegionId,
) -> bool {
    if from.scope.arena == arena && from.scope.region == region {
        return true;
    }
    if from.scope.region != ItemTree::ROOT
        || !matches!(from.scope.arena, Arena::Body(BodyId::Subprogram(..)))
    {
        return false;
    }
    chain(db, project, from)
        .get(1)
        .is_some_and(|f| f.scope.arena == arena && f.scope.region == region)
}
