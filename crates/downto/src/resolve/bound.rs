//! The entity a component instance is bound to where no binding indication
//! of a component configuration names one: the entity aspect of a
//! configuration specification of the configured block (LRM 7.3.1), or the
//! default entity aspect (7.3.3).
//!
//! Name resolution needs this entity to resolve the names of a block
//! configuration nested in a component configuration that has no entity
//! aspect of its own (LRM 3.4.2): they are names of that entity's
//! architecture. Elaboration takes the default entity from here too.
use super::data::{exprs, items, name_path};
use super::scope::Frame;
use super::visible::{decl_kind, imported_query, resolve_path, text_name_query};
use super::{Arena, DeclKey, Def, Pos};
use crate::db::{Db, Project};
use crate::hir::{DeclData, DeclKind, EntityAspect, EntryKind, Instances, ItemTree, RegionId};
use crate::index::{Expect, UnitKind, UnitLookup, UnitSource, lookup_unit};

fn is_entity(db: &dyn Db, d: &Def) -> bool {
    match d {
        Def::Unit(u) => super::unit_id(db, *u).is_some_and(|i| i.kind == UnitKind::Entity),
        _ => false,
    }
}

/// The entity declaration of the default binding indication of an instance
/// of the component `comp`, whose visibility is that at `at` (LRM 7.3.3 a
/// to c): one of the component's simple name directly visible there (a);
/// else one a use clause makes potentially visible and that only the
/// component declaration hides, which would be directly visible without it
/// (b); else the one of that name in the library of the design unit that
/// declares the component (c). Without `at`, rule (c) alone.
///
/// With more than one place in `at`, innermost first, the place is one
/// that lies within the scope of each: an implicit configuration item,
/// within the declarations of its block and within the use clauses of the
/// configuration declaration (3.4.2, 3.4.3). The declarations of the name
/// at the innermost place that has any hide the others, and the use
/// clauses of all of them make their declarations potentially visible
/// together, so that two homographs from different use clauses hide each
/// other (12.3, 12.4).
///
/// Rule (b) is taken when the declarations of the name use clauses make
/// potentially visible are, apart from component declarations, one entity;
/// a declaration of the name in an enclosing declarative region other than
/// the component is not looked for.
///
/// The places in a configuration declaration see what the text gives them
/// (3.4.2, [`super::scope::text_chain`]): not the declarations of a block
/// that an enclosing block configuration configures beyond a block
/// configuration of an external block, explicit or, with `outside`,
/// implicit.
pub(crate) fn default_entity(
    db: &dyn Db,
    project: Project,
    at: &[Frame],
    outside: bool,
    comp: &DeclKey,
) -> Option<UnitSource> {
    let cname = comp.name.clone();
    // The declarations use clauses make potentially visible at the places.
    let used = |frames: &[Frame]| -> Vec<Def> {
        let mut out: Vec<Def> = Vec::new();
        for fr in frames
            .iter()
            .flat_map(|f| super::scope::text_chain(db, project, *f, outside))
        {
            let n = super::imports_before(db, fr.scope, fr.pos);
            let root =
                fr.scope.region == ItemTree::ROOT && matches!(fr.scope.arena, Arena::Unit(_));
            if n == 0 && !root {
                continue;
            }
            let imported = imported_query(db, project, fr.scope, n, cname.clone());
            for d in imported.plain() {
                if !out.contains(d) {
                    out.push(d.clone());
                }
            }
        }
        out
    };
    // b) One the component declaration hides: made potentially visible by
    // a use clause, with no other declaration of the name, and so directly
    // visible without the component.
    let hidden = |used: &[Def]| -> Option<UnitSource> {
        let mut found: Vec<&Def> = Vec::new();
        for d in used {
            if is_entity(db, d) {
                found.push(d);
            } else if !matches!(decl_kind(db, d), Some(DeclKind::Component)) {
                return None;
            }
        }
        match found.as_slice() {
            [Def::Unit(u)] => Some(*u),
            _ => None,
        }
    };
    match at {
        [] => {}
        [f] => {
            let v = text_name_query(db, project, f.scope, f.pos, outside, cname.clone());
            let seen: Vec<&Def> = v.direct.iter().chain(&v.via_use).collect();
            // a) An entity of the name directly visible there.
            let direct: Vec<&Def> = seen.iter().copied().filter(|d| is_entity(db, d)).collect();
            if let [Def::Unit(u)] = direct.as_slice() {
                return Some(*u);
            }
            if seen.iter().any(|d| matches!(d, Def::Decl(k) if k == comp))
                && let Some(u) = hidden(&used(at))
            {
                return Some(u);
            }
        }
        _ => {
            let direct: Vec<Def> = at
                .iter()
                .map(|f| text_name_query(db, project, f.scope, f.pos, outside, cname.clone()))
                .find(|v| !v.direct.is_empty())
                .map(|v| v.direct.clone())
                .unwrap_or_default();
            let used = used(at);
            // a) An entity of the name directly visible there: declared, or
            // made visible by the use clauses alone.
            let visible = if direct.is_empty() { &used } else { &direct };
            if let [d @ Def::Unit(u)] = visible.as_slice()
                && is_entity(db, d)
            {
                return Some(*u);
            }
            if direct
                .iter()
                .any(|d| matches!(d, Def::Decl(k) if k == comp))
                && let Some(u) = hidden(&used)
            {
                return Some(u);
            }
        }
    }
    // c) The entity of the name in the library of the design unit that
    // declares the component.
    let library = super::unit_id(db, comp.arena.unit())?.library;
    match lookup_unit(db, project, library, Expect::Primary, cname, None) {
        UnitLookup::Found(id, src) if id.kind == UnitKind::Entity => Some(src),
        _ => None,
    }
}

/// The entity a component configuration without an entity aspect of its
/// own binds its instances to, for the names of a block configuration
/// nested in it: that of the first configuration specification of the
/// configured block `block` that applies to them (LRM 7.3.1), or else the
/// default entity at the component configuration (7.3.3, whose visibility
/// checks are made where the binding indication is absent). None when that
/// specification names a configuration or is `open`, so that the instances
/// are not fully bound (7.3.2.2), or when nothing is found.
///
/// With `primary`, the entity of the primary binding indication whose
/// formals an incremental binding indication associates (7.3.2.1): that of
/// the configuration specification, a configuration included, and none
/// without one.
pub(super) fn configuration_entity(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    comp_config: RegionId,
    block: Frame,
    primary: bool,
) -> Option<UnitSource> {
    let held = items(db, arena);
    let crate::hir::Owner::ComponentConfiguration { instances, .. } =
        &held.tree().region(comp_config).owner
    else {
        return None;
    };
    let parent = held.tree().region(comp_config).parent?;
    let ex = exprs(db, arena);
    let crate::hir::RegionData::ComponentConfiguration { component, .. } = ex.region(comp_config)
    else {
        return None;
    };
    let path = name_path(&ex, *component)?;
    let comp = match resolve_path(db, project, Frame::new(arena, parent, Pos::END), &path)? {
        Def::Decl(k)
            if matches!(
                decl_kind(db, &Def::Decl(k.clone())),
                Some(DeclKind::Component)
            ) =>
        {
            k
        }
        _ => return None,
    };
    let first = match instances {
        Instances::List(labels) => labels.iter().flatten().next().cloned(),
        _ => None,
    };
    // The configuration specifications of the configured block.
    let Arena::Unit(_) = block.scope.arena else {
        return None;
    };
    let bitems = items(db, block.scope.arena);
    let tree = bitems.tree();
    let bex = exprs(db, block.scope.arena);
    let at = Frame::new(block.scope.arena, block.scope.region, Pos::END);
    let mut named: Vec<crate::base::Name> = Vec::new();
    let mut fallback = None;
    for e in &tree.region(block.scope.region).entries {
        let EntryKind::Decl(d) = e.kind else {
            continue;
        };
        let DeclKind::ConfigurationSpec { instances: spec } = &tree.decl(d).kind else {
            continue;
        };
        let DeclData::ConfigurationSpec {
            component: sc,
            binding,
        } = bex.decl(d)
        else {
            continue;
        };
        let same = name_path(&bex, *sc)
            .and_then(|p| resolve_path(db, project, at, &p))
            .is_some_and(|def| def == Def::Decl(comp.clone()));
        let applies = match (spec, &first) {
            (Instances::List(labels), Some(l)) => labels.iter().flatten().any(|x| x == l),
            (Instances::All, _) => true,
            (Instances::Others, Some(l)) => !named.contains(l),
            (Instances::Others, None) => true,
            (Instances::List(_), None) => {
                if same && fallback.is_none() {
                    fallback = Some(binding.clone());
                }
                false
            }
        };
        if let Instances::List(labels) = spec {
            named.extend(labels.iter().flatten().cloned());
        }
        if !(same && applies) {
            continue;
        }
        return aspect_entity(db, project, &bex, at, binding, primary);
    }
    if let Some(binding) = fallback {
        return aspect_entity(db, project, &bex, at, &binding, primary);
    }
    if primary {
        return None;
    }
    default_entity(
        db,
        project,
        &[Frame::new(arena, comp_config, Pos::END)],
        false,
        &comp,
    )
}

/// The entity an entity aspect of the first form names, or, with
/// `configurations`, one of the second form, as the configuration
/// configures it.
fn aspect_entity(
    db: &dyn Db,
    project: Project,
    ex: &super::data::Exprs,
    at: Frame,
    binding: &crate::hir::Binding,
    configurations: bool,
) -> Option<UnitSource> {
    let name = match &binding.aspect {
        Some(EntityAspect::Entity { name, .. }) => name,
        Some(EntityAspect::Configuration(name)) if configurations => name,
        _ => return None,
    };
    let path = name_path(ex, *name)?;
    match resolve_path(db, project, at, &path)? {
        Def::Unit(u) if is_entity(db, &Def::Unit(u)) => Some(u),
        Def::Unit(u)
            if configurations
                && super::unit_id(db, u).is_some_and(|i| i.kind == UnitKind::Configuration) =>
        {
            let target = crate::index::context_of(db, project, u).target.clone()?;
            match lookup_unit(
                db,
                project,
                target.library,
                Expect::Entity,
                target.primary,
                None,
            ) {
                UnitLookup::Found(_, src) => Some(src),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The parameter of the for generate statement the block specification of
/// the block configuration `region` of `arena` names, when it names one
/// (LRM 3.4.2): the generate specification of such a block configuration
/// is a discrete range or an expression of the parameter's type.
pub(crate) fn generate_parameter(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    region: RegionId,
) -> Option<DeclKey> {
    let held = items(db, arena);
    let tree = held.tree();
    let r = tree.regions.get(region.0 as usize)?;
    let crate::hir::Owner::BlockConfiguration {
        name: Some(name), ..
    } = &r.owner
    else {
        return None;
    };
    let parent = r.parent?;
    if !matches!(
        tree.region(parent).owner,
        crate::hir::Owner::BlockConfiguration { .. }
    ) {
        return None;
    }
    let outer = super::scope::configured(
        db,
        project,
        super::ScopeId {
            arena,
            region: parent,
        },
    )?;
    if super::scope::alternatives_of(db, outer, name).is_some() {
        return None;
    }
    let f = super::scope::label_region(db, outer, name, None)?;
    let gitems = items(db, f.scope.arena);
    let gtree = gitems.tree();
    if !matches!(
        gtree.region(f.scope.region).owner,
        crate::hir::Owner::ForGenerate { .. }
    ) {
        return None;
    }
    let table = super::table::table(db, f.scope.arena);
    gtree
        .region(f.scope.region)
        .entries
        .iter()
        .find_map(|e| match e.kind {
            EntryKind::Decl(d) if matches!(gtree.decl(d).kind, DeclKind::GenerateParameter) => {
                table.key(d).cloned()
            }
            _ => None,
        })
}
