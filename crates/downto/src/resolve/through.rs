//! What an alias seen through a package instance denotes.
//!
//! The name in an alias declaration of an uninstantiated package resolves
//! once, in the text of that package. An instance of the package is
//! equivalent to a package with declarations of its own (LRM 4.9), so the
//! alias seen through the instance denotes the declaration of the instance:
//! every package on the way to it that the uninstantiated package declares
//! is the instance's too, and an interface package is its actual (LRM
//! 6.5.5). The key found is the one a name through the instance gives.
use super::data::{Exprs, block_maps_query, exprs, items, name_path, unit_kind};
use super::imports::{Container, ExportSource, around, export_source_query};
use super::scope::Frame;
use super::table::{RegionSeg, table};
use super::visible::{container_of, decl_kind, resolve_path};
use super::walk::{generic_list_ordinal, interface_of};
use super::{Arena, DeclKey, Def, Instance, Pos};
use crate::base::{FastSet, Name};
use crate::db::{Db, Project};
use crate::hir::{
    Actual, Assoc, BodyId, DeclData, DeclKind, Expr, ItemTree, ListKind, Owner, RegionData,
    RegionId,
};
use crate::index::UnitKind;
use std::sync::Arc;

/// The definition `target` that the name in the declaration of the alias
/// `alias` denotes, as the alias denotes it.
pub(super) fn seen_with(db: &dyn Db, project: Project, target: Def, alias: &DeclKey) -> Def {
    let Def::Decl(mut k) = target else {
        return target;
    };
    let seen = Seen { db, project };
    let through = alias.instance.as_ref().map(|i| (i, alias));
    // An alias of the interface package itself is one of its actual.
    if let Some(i) = seen.holder(&k, through)
        && let Some(actual) = seen.actual(&i.container, &k)
    {
        return actual.into();
    }
    seen.key(&mut k, through);
    Def::Decl(k)
}

/// The package `target` that the declaration `at` names, as `at` names it.
pub(super) fn container_seen_with(
    db: &dyn Db,
    project: Project,
    target: Container,
    at: &DeclKey,
) -> Container {
    match &at.instance {
        Some(i) => Seen { db, project }.container(&target, Some((i, at))),
        None => target,
    }
}

/// The component `k` as a component of the packages that the interface
/// packages it is seen through are associated with.
pub(super) fn component_of_actual(db: &dyn Db, project: Project, mut k: DeclKey) -> DeclKey {
    Seen { db, project }.key(&mut k, None);
    k
}

/// The actual package of the interface package `key`: that of the generic map
/// of the instance it is seen through, or of the header that declares it (LRM
/// 4.7). Its name denotes the actual (LRM 6.5.5). None where neither
/// associates it, as inside an uninstantiated package.
pub(super) fn actual_package(db: &dyn Db, project: Project, key: &DeclKey) -> Option<Container> {
    if key.instance.is_none() {
        return header_package_query(db, project, key.clone());
    }
    let c = Container::Decl(key.clone());
    let actual = Seen { db, project }.container(&c, None);
    (actual != c).then_some(actual)
}

/// The package `c` denotes in the blocks around the text that names it: the
/// name of an interface package of a block denotes its actual (LRM 6.5.5). Name
/// resolution and typing keep the interface package instead, so two names of
/// one package that differ are compared with this.
pub(crate) fn denoted_in_blocks(db: &dyn Db, project: Project, c: &Container) -> Container {
    // `c` and the instances it is seen through, from the innermost.
    let mut names = Vec::new();
    let mut at = Some(c);
    while let Some(c) = at {
        names.push(c);
        at = match c {
            Container::Decl(k) => k.instance.as_ref().map(|i| &i.container),
            Container::Unit(_) => None,
        };
    }
    let outermost = names.pop().unwrap_or(c);
    let actual = match outermost {
        Container::Decl(k) => block_actual(db, project, k),
        Container::Unit(_) => None,
    };
    let Some(actual) = actual else {
        return c.clone();
    };
    // Each is declared in the one before; an interface package among them is
    // the actual of that one.
    let mut seen = denoted_in_blocks(db, project, &actual);
    for c in names.into_iter().rev() {
        let Container::Decl(k) = c else { continue };
        let depth = k.instance.as_ref().map_or(0, |i| i.depth);
        let k = DeclKey {
            instance: Some(Arc::new(Instance::new(seen, depth))),
            ..k.clone()
        };
        let def = Def::Decl(k.clone());
        seen = container_of(db, project, &def).unwrap_or(Container::Decl(k));
    }
    seen
}

/// The package that the generic map of a block statement associates with the
/// interface package `formal` of its header, as named in the region around the
/// block. The generic map stands there (LRM 11.2, 12.3), so following the names
/// leads outwards and ends.
fn block_actual(db: &dyn Db, project: Project, formal: &DeclKey) -> Option<Container> {
    let Arena::Unit(u) = formal.arena else {
        return None;
    };
    let t = table(db, formal.arena);
    let region = t.at.get(t.find(formal)?.0 as usize)?.0;
    let held = items(db, formal.arena);
    let block = held.tree().region(region);
    if !matches!(block.owner, Owner::Block { .. }) {
        return None;
    }
    let maps = block_maps_query(db, u.file, u.ast);
    let exprs = exprs(db, Arena::Body(BodyId::Concurrent(u)));
    let formals = interface_of(db, formal.arena, region, ListKind::Generic);
    let at = Frame::new(formal.arena, block.parent?, Pos::END);
    Seen { db, project }.associated(maps.get(&region)?, &exprs, at, &formals, formal)
}

/// A header map that associates an interface package with itself, which is
/// an error (DT0224), leaves the interface package.
#[salsa::tracked(returns(clone), cycle_result = header_package_cycle)]
pub fn header_package_query(db: &dyn Db, project: Project, key: DeclKey) -> Option<Container> {
    db.note_execution("header package");
    Seen { db, project }.header_actual(&key)
}

fn header_package_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _key: DeclKey,
) -> Option<Container> {
    None
}

/// The actual package of `formal` in the generic map of the instance `site`,
/// which is seen through no other one. None where its name needs that actual
/// itself.
#[salsa::tracked(returns(clone), cycle_result = mapped_package_cycle)]
pub fn mapped_package_query(
    db: &dyn Db,
    project: Project,
    site: Container,
    formal: DeclKey,
) -> Option<Container> {
    db.note_execution("mapped package");
    Seen { db, project }.mapped(&site, &formal)
}

fn mapped_package_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _site: Container,
    _formal: DeclKey,
) -> Option<Container> {
    None
}

/// An instance, and a declaration seen through it: the arena and the region
/// path of the uninstantiated package are the declaration's.
type Through<'k> = Option<(&'k Arc<Instance>, &'k DeclKey)>;

struct Seen<'a> {
    db: &'a dyn Db,
    project: Project,
}

impl Seen<'_> {
    fn is_interface_package(&self, k: &DeclKey) -> bool {
        matches!(
            decl_kind(self.db, &Def::Decl(k.clone())),
            Some(DeclKind::InterfacePackage { .. })
        )
    }

    /// The innermost instance whose uninstantiated package declares the
    /// unmarked key `k`: that of `through`, or one around it, as its package
    /// can be a package of an instance too (LRM 4.9).
    fn holder(&self, k: &DeclKey, through: Through<'_>) -> Option<Arc<Instance>> {
        let (i, at) = through?;
        if k.instance.is_some() {
            return None;
        }
        if inside(k, i, at) {
            return Some(i.clone());
        }
        let mut next = around(self.db, self.project, i);
        while let Some((i, at)) = next {
            if inside(k, &i, &at) {
                return Some(i);
            }
            next = around(self.db, self.project, &i);
        }
        None
    }

    fn key(&self, k: &mut DeclKey, through: Through<'_>) {
        match &k.instance {
            None => {
                if let Some(i) = self.holder(k, through) {
                    k.instance = Some(i);
                }
            }
            Some(j) => {
                let container = self.container(&j.container, through);
                if container != j.container {
                    k.instance = Some(Arc::new(Instance::new(container, j.depth)));
                }
            }
        }
    }

    fn container(&self, c: &Container, through: Through<'_>) -> Container {
        let mut c = c.clone();
        // A header map that associates interface packages with each other,
        // which is an error (DT0224), stops at the first one met again.
        let mut seen: FastSet<DeclKey> = FastSet::default();
        loop {
            let Container::Decl(k) = &c else {
                return c;
            };
            if !self.is_interface_package(k) || !seen.insert(k.clone()) {
                break;
            }
            if k.instance.is_some() {
                // The instance it is selected from is seen through the same
                // one, and can be the actual of an interface package.
                let mut k = k.clone();
                self.key(&mut k, through);
                let bare = Container::Decl(k.uninstantiated());
                return self.container(&bare, k.instance.as_ref().map(|i| (i, &k)));
            }
            // The generic map is that of the instance, or stands in the
            // header of the package itself (LRM 4.7).
            if let Some(i) = self.holder(k, through)
                && let Some(p) = self.actual(&i.container, k)
            {
                // It can be an interface package that a header associates.
                return self.container(&p, None);
            }
            match header_package_query(self.db, self.project, k.clone()) {
                Some(p) => c = p,
                None => break,
            }
        }
        if let Container::Decl(k) = &mut c {
            self.key(k, through);
        }
        c
    }

    /// The actual package that the generic map of the instance `site`
    /// associates with the interface package `formal`. The search ends: a
    /// name in one unit selects nothing from another on the same cycle of
    /// units (LRM 13.5, DT0211), nothing can be selected from an instance in
    /// its own generic map (LRM 12.3), and within a unit a generic map names
    /// what is declared before it. Only through an instance of a package in
    /// that package, an error (LRM 4.9, DT0218), can the map lead to itself:
    /// then the actual is not known (see [`mapped_package_query`]).
    fn actual(&self, site: &Container, formal: &DeclKey) -> Option<Container> {
        // An instance that another instance holds: the generic map stands in
        // the uninstantiated package, and names what is declared there.
        if let Container::Decl(k) = site
            && let Some(i) = &k.instance
        {
            let p = self.actual(&Container::Decl(k.uninstantiated()), formal)?;
            return Some(self.container(&p, Some((i, k))));
        }
        mapped_package_query(self.db, self.project, site.clone(), formal.clone())
    }

    /// The same for an instance that no other one holds.
    fn mapped(&self, site: &Container, formal: &DeclKey) -> Option<Container> {
        let (at, map, exprs) = self.generic_map(site)?;
        let formals = match export_source_query(self.db, self.project, site.clone()) {
            ExportSource::Through(Container::Unit(u), _) => {
                interface_of(self.db, Arena::Unit(u), ItemTree::ROOT, ListKind::Generic)
            }
            ExportSource::Through(Container::Decl(p), _) => {
                let d = table(self.db, p.arena).find(&p)?;
                let region = items(self.db, p.arena).tree().decl(d).region?;
                interface_of(self.db, p.arena, region, ListKind::Generic)
            }
            _ => return None,
        };
        self.associated(&map, &exprs, at, &formals, formal)
    }

    /// The actual package of the interface package `formal` in the generic
    /// map of the header that declares it. Units on a cycle do not look into
    /// each other, so headers alone never lead back here without end.
    fn header_actual(&self, formal: &DeclKey) -> Option<Container> {
        let t = table(self.db, formal.arena);
        let region = t.at.get(t.find(formal)?.0 as usize)?.0;
        let held = items(self.db, formal.arena);
        let tree = held.tree();
        if !tree.has_generic_map(region) {
            return None;
        }
        let exprs = exprs(self.db, formal.arena);
        let map = match exprs.region(region) {
            RegionData::GenericMap(map) => map.clone(),
            _ => tree
                .decls
                .iter()
                .position(|d| d.region == Some(region))
                .and_then(|d| match exprs.decl(crate::hir::DeclId(d as u32)) {
                    DeclData::Package {
                        generic_map: Some(map),
                        ..
                    } => Some(map.clone()),
                    _ => None,
                })?,
        };
        let formals = interface_of(self.db, formal.arena, region, ListKind::Generic);
        // In scope are the generics, not the declarative part (LRM 12.1).
        let after = generic_list_ordinal(tree, region).map_or(Pos::END, Pos::through);
        let at = Frame::new(formal.arena, region, after);
        self.associated(&map, &exprs, at, &formals, formal)
    }

    /// The generic map of a package instantiation, and where it stands.
    fn generic_map(&self, site: &Container) -> Option<(Frame, Vec<Assoc>, Exprs)> {
        match site {
            Container::Unit(u) => {
                if unit_kind(self.db, *u) != Some(UnitKind::PackageInstance) {
                    return None;
                }
                let arena = Arena::Unit(*u);
                let exprs = exprs(self.db, arena);
                let RegionData::Instance {
                    generic_map: Some(map),
                    ..
                } = exprs.region(ItemTree::ROOT)
                else {
                    return None;
                };
                let map = map.clone();
                Some((Frame::new(arena, ItemTree::ROOT, Pos::END), map, exprs))
            }
            Container::Decl(k) => {
                let t = table(self.db, k.arena);
                let d = t.find(k)?;
                let (region, pos): (RegionId, Pos) = t.at.get(d.0 as usize).copied()?;
                let exprs = exprs(self.db, k.arena);
                let DeclData::Package {
                    uninstantiated: Some(_),
                    generic_map: Some(map),
                } = exprs.decl(d)
                else {
                    return None;
                };
                let map = map.clone();
                Some((Frame::new(k.arena, region, pos), map, exprs))
            }
        }
    }

    /// The package that the element of `map` for `formal` names.
    fn associated(
        &self,
        map: &[Assoc],
        exprs: &Exprs,
        at: Frame,
        formals: &[(Name, Def)],
        formal: &DeclKey,
    ) -> Option<Container> {
        let position = formals
            .iter()
            .position(|(_, d)| matches!(d, Def::Decl(k) if k == formal))?;
        let element = map.iter().enumerate().find(|(i, a)| match a.formal {
            Some(f) => matches!(exprs.expr(f), Expr::Name(n) if *n == formals[position].0),
            None => *i == position,
        });
        let Actual::Expr(x) = element?.1.actual else {
            return None;
        };
        let def = resolve_path(self.db, self.project, at, &name_path(exprs, x)?)?;
        container_of(self.db, self.project, &def)
    }
}

/// Whether the unmarked key `k` is a declaration of the uninstantiated
/// package that `at` is seen through the instance `i` of.
fn inside(k: &DeclKey, i: &Instance, at: &DeclKey) -> bool {
    let prefix: &[RegionSeg] = &at.region[..(i.depth as usize).min(at.region.len())];
    k.instance.is_none() && k.arena == at.arena && k.region.starts_with(prefix)
}
