//! Names visible by selection in packages, and the use clauses and context
//! references of each region (LRM 12.4, 13.4).
use super::data::{decl_target, instance_target, items, unit_kind};
use super::scope::{Frame, chain};
use super::table::{ItemDef, Table, table};
use super::visible::{
    Selected, alias_members, container_of, decl_kind, item_def_in, lookup, resolve_path, select,
    what,
};
use super::{Arena, Def, Issue, NameUse, Pos, Res, ScopeId, Site, code};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::hir::{DeclKind, EntryKind, ItemTree, RegionId, Seg, SubprogramForm};
use crate::index::{Expect, UnitKind, UnitLookup, UnitSource, lookup_unit};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Something declarations can be selected from by a use clause or an
/// expanded name: a package or package instance unit, or a nested package,
/// package instance or interface package declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Container {
    Unit(UnitSource),
    Decl(super::DeclKey),
}

impl From<Container> for Def {
    fn from(c: Container) -> Self {
        match c {
            Container::Unit(u) => Self::Unit(u),
            Container::Decl(k) => Self::Decl(k),
        }
    }
}

/// The names a container makes visible by selection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exports {
    pub names: BTreeMap<Name, Vec<Def>>,
    /// Per type designator, the enumeration literals, physical units and
    /// implicit operations a use clause naming the type also makes visible.
    pub extras: BTreeMap<Name, BTreeMap<Name, Vec<Def>>>,
    /// An instance whose uninstantiated package does not resolve, which
    /// was reported there: it exports nothing, and names selected from it
    /// or made visible by using it are not reported again.
    pub broken: bool,
}

/// Exports of an instance whose package does not resolve.
fn broken() -> Option<Exports> {
    Some(Exports {
        broken: true,
        ..Exports::default()
    })
}

pub(crate) fn exports(db: &dyn Db, project: Project, c: Container) -> Arc<Exports> {
    exports_query(db, project, c)
}

#[salsa::tracked(returns(clone), cycle_result = exports_cycle)]
pub fn exports_query(db: &dyn Db, project: Project, c: Container) -> Arc<Exports> {
    db.note_execution("exports");
    Arc::new(compute_exports(db, project, &c).unwrap_or_default())
}

fn exports_cycle(db: &dyn Db, _id: salsa::Id, _project: Project, _c: Container) -> Arc<Exports> {
    db.note_execution("binding cycle");
    Arc::default()
}

/// The declarations of `name` a container makes visible by selection, and
/// with `item` those `use c.item` makes visible with it (the literals,
/// units and operations of a type). A unit that names one member depends
/// on that member alone: adding an unrelated declaration to a package
/// does not re-resolve its users.
#[salsa::tracked(returns(clone), cycle_result = exported_cycle)]
pub fn exported_query(
    db: &dyn Db,
    project: Project,
    c: Container,
    item: Option<Name>,
    name: Name,
) -> Arc<[Def]> {
    db.note_execution("exported");
    match export_source_query(db, project, c.clone()) {
        // The instance's exports are those of its uninstantiated package,
        // seen through it: look the name up there and mark what it finds.
        ExportSource::Through(inner, instance) => {
            let view = View::new(db, project, inner, instance);
            let found = exported_query(db, project, view.of.clone(), item, name);
            let mut defs = found.to_vec();
            view.mark(&mut defs);
            return Arc::from(defs);
        }
        ExportSource::Alias(inner) => return exported_query(db, project, inner, item, name),
        _ => {}
    }
    let e = exports(db, project, c);
    let defs = match &item {
        None => e.names.get(&name),
        Some(i) => e.extras.get(i).and_then(|x| x.get(&name)),
    };
    defs.map(|d| Arc::from(d.as_slice()))
        .unwrap_or_else(|| Arc::from([]))
}

fn exported_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _c: Container,
    _item: Option<Name>,
    _name: Name,
) -> Arc<[Def]> {
    db.note_execution("binding cycle");
    Arc::from([])
}

pub(crate) fn exported(db: &dyn Db, project: Project, c: &Container, name: &Name) -> Arc<[Def]> {
    exported_query(db, project, c.clone(), None, name.clone())
}

/// Where the exports of a container come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportSource {
    /// Exports nothing.
    Nothing,
    /// An instance whose uninstantiated package does not resolve, or is
    /// not generic: see [`Exports::broken`].
    Broken,
    /// The declarations of a region, seen through an instance if any.
    Region(Arena, RegionId, Option<Arc<super::Instance>>),
    /// The exports of the uninstantiated package of an instance or
    /// interface package, seen through it.
    Through(Container, Arc<super::Instance>),
    /// The exports of the container an alias denotes.
    Alias(Container),
}

/// Where the exports of `c` come from. A query of its own, so that a name
/// selected from an instance is found in the uninstantiated package's
/// exports without building the instance's exports.
#[salsa::tracked(returns(clone), cycle_result = export_source_cycle)]
pub fn export_source_query(db: &dyn Db, project: Project, c: Container) -> ExportSource {
    db.note_execution("export source");
    compute_source(db, project, &c).unwrap_or(ExportSource::Nothing)
}

fn export_source_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _c: Container,
) -> ExportSource {
    db.note_execution("binding cycle");
    ExportSource::Nothing
}

fn compute_exports(db: &dyn Db, project: Project, c: &Container) -> Option<Exports> {
    match export_source_query(db, project, c.clone()) {
        ExportSource::Nothing => None,
        ExportSource::Broken => broken(),
        ExportSource::Region(arena, region, instance) => {
            let e = region_exports(db, project, arena, region);
            Some(match (c, instance) {
                (Container::Decl(k), Some(i)) => View::declared_in(db, project, k, i).exports(e),
                _ => e,
            })
        }
        ExportSource::Through(inner, instance) => {
            let view = View::new(db, project, inner, instance);
            let e = (*exports(db, project, view.of.clone())).clone();
            Some(view.exports(e))
        }
        ExportSource::Alias(inner) => Some((*exports(db, project, inner)).clone()),
    }
}

fn compute_source(db: &dyn Db, project: Project, c: &Container) -> Option<ExportSource> {
    match c {
        Container::Unit(u) => match unit_kind(db, *u)? {
            UnitKind::Package => Some(ExportSource::Region(Arena::Unit(*u), ItemTree::ROOT, None)),
            UnitKind::PackageInstance => {
                let path = instance_target(db, *u)?;
                let frame = Frame::new(Arena::Unit(*u), ItemTree::ROOT, Pos::END);
                let Some(target) = resolve_path(db, project, frame, &path) else {
                    return Some(ExportSource::Broken);
                };
                let inner = container_of(db, project, &target)?;
                if on_cycle(db, project, *u, &inner) {
                    return Some(ExportSource::Broken);
                }
                (inner != *c).then(|| instantiate(db, c, inner))
            }
            _ => None,
        },
        Container::Decl(k) => {
            let t = table(db, k.arena);
            let d = t.find(k)?;
            let it = items(db, k.arena);
            let decl = it.tree().decl(d);
            match decl.kind {
                // The methods of a protected type, selected from an object
                // of the type (LRM 8.3); never a container of use clauses.
                DeclKind::Package { .. } | DeclKind::Type(crate::hir::TypeKind::Protected) => Some(
                    ExportSource::Region(k.arena, decl.region?, k.instance.clone()),
                ),
                DeclKind::PackageInstance
                | DeclKind::InterfacePackage { .. }
                | DeclKind::Alias { .. } => {
                    let path = decl_target(db, k.arena, d)?;
                    let (region, pos) = t.at.get(d.0 as usize).copied()?;
                    let Some(target) =
                        resolve_path(db, project, Frame::new(k.arena, region, pos), &path)
                    else {
                        return Some(ExportSource::Broken);
                    };
                    let inner = container_of(db, project, &target)?;
                    if inner == *c {
                        return None;
                    }
                    // What the declaration names is seen as it is.
                    let inner = super::through::container_seen_with(db, project, inner, k);
                    if on_cycle(db, project, k.arena.unit(), &inner) {
                        return Some(ExportSource::Broken);
                    }
                    Some(if matches!(decl.kind, DeclKind::Alias { .. }) {
                        ExportSource::Alias(inner)
                    } else {
                        instantiate(db, c, inner)
                    })
                }
                _ => None,
            }
        }
    }
}

/// Whether `inner` is a package unit on a naming cycle with `unit`, which
/// names it: it exports nothing there (see [`super::cycles`]).
fn on_cycle(db: &dyn Db, project: Project, unit: UnitSource, inner: &Container) -> bool {
    matches!(inner, Container::Unit(v) if super::cycles::mutual(db, project, unit, *v))
}

/// The exports of the uninstantiated package `inner` as seen through the
/// instance or interface package `c`.
fn instantiate(db: &dyn Db, c: &Container, inner: Container) -> ExportSource {
    // Only an uninstantiated package can be instantiated (LRM 4.9). The type
    // stage reports another, and nothing is selected from the instance of a
    // package that a package declaration declares.
    if is_package(db, &inner) && !uninstantiated_package(db, &inner) {
        return ExportSource::Broken;
    }
    let depth = match &inner {
        Container::Unit(_) => 0,
        Container::Decl(k) => k.region.len() as u32 + 1,
    };
    let instance = Arc::new(super::Instance::new(c.clone(), depth));
    ExportSource::Through(inner, instance)
}

/// Whether a package unit is uninstantiated: it has a generic list and no
/// generic map (LRM 4.7).
pub(crate) fn uninstantiated_unit(db: &dyn Db, u: crate::index::UnitSource) -> bool {
    unit_kind(db, u) == Some(UnitKind::Package)
        && generic_unit_query(db, u.file, u.ast)
        && !items(db, Arena::Unit(u))
            .tree()
            .has_generic_map(ItemTree::ROOT)
}

/// Whether a package declared in another region is uninstantiated: it has
/// a generic list and no generic map (LRM 4.7).
pub(super) fn uninstantiated_decl(db: &dyn Db, k: &super::DeclKey) -> bool {
    let base = k.uninstantiated();
    let t = table(db, base.arena);
    let it = items(db, base.arena);
    let Some(d) = t.find(&base) else {
        return false;
    };
    let tree = it.tree();
    let decl = tree.decl(d);
    matches!(decl.kind, DeclKind::Package { generic: true })
        && decl.region.is_some_and(|r| !tree.has_generic_map(r))
}

/// Whether a package is declared by a package declaration, so that it is no
/// instance, interface package or alias.
fn is_package(db: &dyn Db, c: &Container) -> bool {
    match c {
        Container::Unit(u) => unit_kind(db, *u) == Some(UnitKind::Package),
        Container::Decl(k) => {
            let base = k.uninstantiated();
            let t = table(db, base.arena);
            let it = items(db, base.arena);
            t.find(&base)
                .is_some_and(|d| matches!(it.tree().decl(d).kind, DeclKind::Package { .. }))
        }
    }
}

/// Whether a package is uninstantiated (LRM 4.7): neither an ordinary one, nor
/// one with a generic map, nor an instance.
pub(crate) fn uninstantiated_package(db: &dyn Db, c: &Container) -> bool {
    match c {
        Container::Unit(u) => uninstantiated_unit(db, *u),
        Container::Decl(k) => uninstantiated_decl(db, k),
    }
}

/// Whether a declaration is an uninstantiated subprogram: one with a
/// generic list and no generic map (LRM 4.2.1).
pub(crate) fn is_uninstantiated_subprogram(db: &dyn Db, k: &super::DeclKey) -> bool {
    let k = k.uninstantiated();
    // Asked for each candidate of a call, most of which are not generic.
    let Some(DeclKind::Subprogram {
        generic: true,
        form,
        ..
    }) = super::decl_kind_query(db, k.arena.unit().file, k.clone())
    else {
        return false;
    };
    if form == SubprogramForm::Instance {
        return false;
    }
    let Some(d) = table(db, k.arena).find(&k) else {
        return false;
    };
    let it = items(db, k.arena);
    let tree = it.tree();
    !(tree.decl(d).region).is_some_and(|r| tree.has_generic_map(r))
}

/// Whether a package unit has a generic list. Kept per unit: an expanded
/// name asks it at every selection, and the answer scans the unit's
/// declarations.
#[salsa::tracked(returns(copy))]
pub fn generic_unit_query(
    db: &dyn Db,
    file: crate::db::SourceFile,
    ast: crate::index::FileAstId,
) -> bool {
    db.note_execution("generic unit");
    let u = UnitSource { file, ast };
    let it = items(db, Arena::Unit(u));
    let tree = it.tree();
    tree.regions.first().is_some_and(|root| {
        root.entries.iter().any(|e| {
            matches!(e.kind, EntryKind::Interface(l)
                if tree.region(l).owner
                    == crate::hir::Owner::Interface(crate::hir::ListKind::Generic))
        })
    })
}

/// The uninstantiated package of the instance `i`, when it is itself seen
/// through an instance, and that instance: the declarations around the
/// package are seen through it (LRM 4.9).
pub(super) fn around(
    db: &dyn Db,
    project: Project,
    i: &super::Instance,
) -> Option<(Arc<super::Instance>, super::DeclKey)> {
    match export_source_query(db, project, i.container.clone()) {
        ExportSource::Through(Container::Decl(p), _) => p.instance.clone().map(|i| (i, p)),
        _ => None,
    }
}

/// How the declarations a package exports are seen through an instance of
/// it (LRM 4.9): its own through that instance, and those of the package
/// around it, when it is itself declared in an instance, through that one.
struct View {
    /// The uninstantiated package, seen through no instance.
    of: Container,
    /// The instances, each with the arena and the region path of its
    /// uninstantiated package, the innermost package first.
    seen: Vec<(Arena, Vec<super::RegionSeg>, Arc<super::Instance>)>,
}

impl View {
    /// The package `inner` seen through its instance `instance`. When
    /// `inner` is named through another instance, as `i.y`, it is a package
    /// of that instance.
    fn new(
        db: &dyn Db,
        project: Project,
        inner: Container,
        instance: Arc<super::Instance>,
    ) -> Self {
        match inner {
            Container::Unit(u) => Self {
                seen: vec![(Arena::Unit(u), Vec::new(), instance)],
                of: Container::Unit(u),
            },
            Container::Decl(k) => {
                let mut path = k.region.to_vec();
                path.push(super::RegionSeg::Decl(k.name.clone(), k.which.clone()));
                let mut seen = vec![(k.arena, path, instance)];
                if let Some(outer) = &k.instance {
                    seen.extend(Self::declared_in(db, project, &k, outer.clone()).seen);
                }
                Self {
                    of: Container::Decl(k.uninstantiated()),
                    seen,
                }
            }
        }
    }

    /// The declaration `k` of a package seen through its instance
    /// `instance`.
    fn declared_in(
        db: &dyn Db,
        project: Project,
        k: &super::DeclKey,
        instance: Arc<super::Instance>,
    ) -> Self {
        let mut seen = Vec::new();
        let mut at = Some((instance, k.clone()));
        while let Some((i, k)) = at {
            at = around(db, project, &i);
            let depth = (i.depth as usize).min(k.region.len());
            seen.push((k.arena, k.region[..depth].to_vec(), i));
        }
        Self {
            of: Container::Decl(k.uninstantiated()),
            seen,
        }
    }

    fn exports(&self, mut e: Exports) -> Exports {
        for defs in e.names.values_mut() {
            self.mark(defs);
        }
        for extra in e.extras.values_mut() {
            for defs in extra.values_mut() {
                self.mark(defs);
            }
        }
        e
    }

    /// Mark each declaration with the instance it is seen through. One
    /// declared elsewhere, as a literal that an alias of a type of another
    /// package declares with it (LRM 6.6.3), belongs to none.
    fn mark(&self, defs: &mut [Def]) {
        for d in defs {
            if let Def::Decl(k) | Def::Implicit(k) = d
                && k.instance.is_none()
                && let Some((.., i)) = (self.seen.iter())
                    .find(|(a, path, _)| *a == k.arena && k.region.starts_with(path))
            {
                k.instance = Some(i.clone());
            }
        }
    }
}

/// The declarations of one region, as seen by selection.
fn region_exports(db: &dyn Db, project: Project, arena: Arena, region: RegionId) -> Exports {
    let t = table(db, arena);
    let it = items(db, arena);
    let tree = it.tree();
    let mut out = Exports::default();
    let lookup = t.lookup.get(region.0 as usize).copied().unwrap_or(region);
    for (name, list) in t.region(lookup).sorted_names() {
        let mut plain = false;
        // The predefined operators of every type share their names, so a list
        // can be as long as the region. Only a long one is worth hashing.
        let mut met: FastSet<Def> = FastSet::default();
        for item in list {
            if matches!(item.def, ItemDef::Library(_) | ItemDef::Unit) {
                continue;
            }
            // A second non-overloadable declaration of the name is a
            // duplicate, reported in its region: users see the first.
            if matches!(item.def, ItemDef::Decl(_)) && !item.overloadable {
                if plain {
                    continue;
                }
                plain = true;
            }
            if let Some(def) = item_def_in(db, &t, arena, item) {
                // An incomplete type and its full declaration are one.
                let defs = out.names.entry(name.clone()).or_default();
                let new = match list.len() {
                    0..=64 => !defs.contains(&def),
                    _ => met.insert(def.clone()),
                };
                if new {
                    defs.push(def);
                }
            }
        }
    }
    // The literals, units and operations type aliases implicitly alias,
    // also made visible by a use clause naming the alias.
    for &(_, d) in &t.region(lookup).aliases {
        let (Some(key), Some(alias)) = (t.key(d), tree.decl(d).name.clone()) else {
            continue;
        };
        for (name, defs) in alias_members(db, project, key).iter() {
            out.names
                .entry(name.clone())
                .or_default()
                .extend(defs.iter().cloned());
            out.extras
                .entry(alias.clone())
                .or_default()
                .entry(name.clone())
                .or_default()
                .extend(defs.iter().cloned());
        }
    }
    // Literals, units and implicit operations of each type. The type of a
    // literal or unit is the type declaration of the same source.
    let mut types: FastMap<crate::hir::Src, crate::hir::DeclId> = FastMap::default();
    for (i, x) in tree.decls.iter().enumerate() {
        if matches!(x.kind, DeclKind::Type(_)) {
            types.entry(x.src).or_insert(crate::hir::DeclId(i as u32));
        }
    }
    for (name, list) in t.region(lookup).sorted_names() {
        for item in list {
            let (ItemDef::Decl(d) | ItemDef::Implicit(d)) = item.def else {
                continue;
            };
            let decl = tree.decl(d);
            let owner_type = match (&item.def, &decl.kind) {
                (ItemDef::Implicit(_), _) => Some(d),
                (_, DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. }) => {
                    types.get(&decl.src).copied()
                }
                _ => None,
            };
            let Some(ty) = owner_type else { continue };
            let Some(type_name) = tree.decl(ty).name.clone() else {
                continue;
            };
            if let Some(def) = item_def_in(db, &t, arena, item) {
                out.extras
                    .entry(type_name)
                    .or_default()
                    .entry(name.clone())
                    .or_default()
                    .push(def);
            }
        }
    }
    out
}

/// What a use clause or context reference makes visible.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportKind {
    /// `use p.all`
    All(Container),
    /// `use p.x`: every declaration of `x` in `p`.
    Item(Container, Name),
    /// `use lib.unit`
    Unit(UnitSource, Name),
    /// `use lib.all`
    LibraryAll(Name),
    /// A library clause of a referenced context declaration: the library
    /// name becomes directly visible.
    Library(Name),
    /// A use clause whose name did not resolve: it might make any name
    /// visible (None, for `.all`) or the one it selects.
    Unknown(Option<Name>),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Import {
    pub pos: Pos,
    pub kind: ImportKind,
}

/// The resolved use clauses of a region, with the name uses and
/// diagnostics of their selected names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionImports {
    pub imports: Vec<Import>,
    /// A use clause of the context clause selected members of a unit.
    pub members_selected: bool,
    pub uses: Vec<NameUse>,
    pub issues: Vec<Issue>,
}

/// The imports of every use clause and context reference of a region.
pub(crate) fn region_imports(db: &dyn Db, project: Project, scope: ScopeId) -> Arc<RegionImports> {
    let n = table(db, scope.arena).region(scope.region).uses.len() as u32;
    region_imports_query(db, project, scope, n)
}

/// How many use clauses of a region precede `pos`: their imports are the
/// ones visible there. Resolving a name inside the region's declarative part never
/// needs the clauses after the name, so a use clause can name an alias or
/// a package instance declared before it in the same region without
/// depending on itself.
pub(crate) fn imports_before(db: &dyn Db, scope: ScopeId, pos: Pos) -> u32 {
    imports_before_in(&table(db, scope.arena), scope.region, pos)
}

/// Whether an alias without a signature stands in the region of `scope`
/// before `pos`.
pub(crate) fn alias_before(db: &dyn Db, scope: ScopeId, pos: Pos) -> bool {
    let t = table(db, scope.arena);
    let lookup = t.lookup.get(scope.region.0 as usize).copied();
    let aliases = &t.region(lookup.unwrap_or(scope.region)).aliases;
    aliases.first().is_some_and(|(p, _)| *p < pos)
}

/// [`imports_before`] with the table of the region's arena at hand.
pub(crate) fn imports_before_in(t: &Table, region: RegionId, pos: Pos) -> u32 {
    let uses = &t.region(region).uses;
    uses.partition_point(|(p, _)| *p < pos) as u32
}

/// The imports of the first `upto` use clauses and context references of
/// a region, in order.
#[salsa::tracked(returns(clone), cycle_result = imports_cycle)]
pub fn region_imports_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    upto: u32,
) -> Arc<RegionImports> {
    db.note_execution("region_imports");
    let mut out = RegionImports::default();
    let mut seen = OwnIndex::default();
    let it = items(db, scope.arena);
    let tree = it.tree();
    let Some(region) = tree.regions.get(scope.region.0 as usize) else {
        return Arc::new(out);
    };
    let t = table(db, scope.arena);
    // The implicit `use std.standard.all` of every unit but a context
    // declaration and STANDARD itself.
    if scope.region == ItemTree::ROOT
        && let Arena::Unit(u) = scope.arena
        && let Some(kind) = unit_kind(db, u)
        && kind != UnitKind::Context
    {
        let own = super::data::stub(db, u);
        let is_standard = u.file.library(db).as_str() == "std"
            && own.is_some_and(|s| s.name.as_str() == "standard");
        if !is_standard
            && let UnitLookup::Found(_, source) = lookup_unit(
                db,
                project,
                Name::new("std"),
                Expect::Package,
                Name::new("standard"),
                None,
            )
        {
            out.imports.push(Import {
                pos: Pos::START,
                kind: ImportKind::All(Container::Unit(source)),
            });
        }
    }
    // The unit's context clause, or a context declaration's items: the
    // first use clauses and context references of the root region, as many
    // as the index lists. The index reports their library and unit names.
    let context_items = match scope.arena {
        Arena::Unit(u) if scope.region == ItemTree::ROOT => {
            super::data::stub(db, u).map_or(0, |s| {
                s.context
                    .iter()
                    .filter(|c| !matches!(c, crate::index::ContextItem::Library(_)))
                    .count()
            })
        }
        _ => 0,
    };
    let in_context_clause = |index: u32| (index as usize) < context_items;
    // The index checks the first segment of a context clause's use clause
    // until one selects members of a unit (including in the primary unit's
    // context clause); from then on a first segment may be one of those
    // members, and resolution checks it.
    if context_items > 0
        && let Arena::Unit(u) = scope.arena
        && let Some(kind) = unit_kind(db, u)
        && let Some(primary) = super::scope::extended_unit(db, project, u, kind)
    {
        let p = ScopeId {
            arena: Arena::Unit(primary),
            region: ItemTree::ROOT,
        };
        let n = super::data::stub(db, primary).map_or(0, |s| {
            s.context
                .iter()
                .filter(|c| !matches!(c, crate::index::ContextItem::Library(_)))
                .count()
        });
        out.members_selected = region_imports_query(db, project, p, n as u32).members_selected;
    }
    let uses = t.region(scope.region).uses.clone();
    for (pos, index) in uses.into_iter().take(upto as usize) {
        let Some(clause) = region.uses.get(index as usize) else {
            continue;
        };
        let context = in_context_clause(index);
        let frames = if context {
            context_chain(db, project, scope, pos)
        } else {
            chain(db, project, Frame { scope, pos })
        };
        // In the block configuration of an external block, a prefix the
        // frames the text gives leave without a candidate falls back to
        // these, the deviation DT0908 (LRM 3.4.2, 12.2, 12.3).
        let fallback = if context {
            None
        } else {
            super::scope::fallback_frames(db, project, Frame { scope, pos })
        };
        for (ni, segs) in clause.names.iter().enumerate() {
            let Some(segs) = segs else { continue };
            let site = |seg: u32| Site::Use {
                scope,
                clause: index,
                name: ni as u32,
                seg,
            };
            let checked = context && !out.members_selected;
            let mut use_clause = UseClause {
                db,
                project,
                scope,
                frames: &frames,
                fallback: fallback.as_deref(),
                pos,
                context,
                checked,
                first_library: false,
                own: false,
                out: &mut out,
                seen: &mut seen,
            };
            if clause.context {
                use_clause.context_reference(segs, &site);
            } else {
                let before = use_clause.out.imports.len();
                use_clause.use_name(segs, &site);
                if context && (segs.len() > 2 || (segs.len() > 1 && !use_clause.first_library)) {
                    use_clause.out.members_selected = true;
                }
                // A use clause that failed, already diagnosed: the names it
                // might make visible are not reported again.
                if use_clause.out.imports.len() == before && !use_clause.own {
                    let item = match segs.last() {
                        Some(Seg::Name(n)) => Some(n.clone()),
                        _ => None,
                    };
                    use_clause.push(ImportKind::Unknown(item));
                }
            }
        }
    }
    Arc::new(out)
}

fn imports_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _upto: u32,
) -> Arc<RegionImports> {
    db.note_execution("binding cycle");
    Arc::default()
}

struct UseClause<'a> {
    db: &'a dyn Db,
    project: Project,
    scope: ScopeId,
    frames: &'a [Frame],
    /// The frames of [`super::scope::fallback_frames`] for a use clause in
    /// the block configuration of an external block.
    fallback: Option<&'a [Frame]>,
    pos: Pos,
    /// An item of a unit's context clause: the index has reported its
    /// library and unit names already.
    context: bool,
    /// The index has checked the first segment and what it selects.
    checked: bool,
    /// The first segment denotes a library.
    first_library: bool,
    /// The clause names the package it is declared in, whose declarations
    /// are directly visible there already: it imports nothing.
    own: bool,
    out: &'a mut RegionImports,
    seen: &'a mut OwnIndex,
}

/// What the imports of a region so far make visible without selecting
/// from a container, by name: what a later clause needs to resolve a first
/// segment that a declaration of the region already denotes, without
/// scanning every earlier clause.
#[derive(Default)]
pub(crate) struct OwnIndex {
    /// Positions of library clauses of referenced contexts, by name.
    pub libraries: FastMap<Name, Vec<Pos>>,
    /// The first clause that failed to resolve its `.all`.
    pub unknown_all: Option<Pos>,
    /// The first failed clause for each name it would have selected.
    pub unknown_items: FastMap<Name, Pos>,
}

impl UseClause<'_> {
    fn record(&mut self, site: Site, name: &Name, res: Res) {
        self.out.uses.push(NameUse {
            site,
            name: name.clone(),
            res,
            at: None,
        });
    }

    fn issue(&mut self, code: &'static str, site: Site, message: String) {
        self.out.issues.push(Issue {
            code,
            site,
            message,
            related: Vec::new(),
        });
    }

    /// What the first segment `name` of a use clause denotes: what the
    /// frames give it, else, in the block configuration of an external
    /// block, what the fallback frames give it, the deviation DT0908; then
    /// the clause selects from it with those frames.
    fn lookup_first(&mut self, name: &Name, site: &Site) -> super::Visible {
        let v = lookup(
            self.db,
            self.project,
            self.frames,
            name,
            Some((self.scope, &self.out.imports, &*self.seen)),
        );
        if !v.candidates().is_empty() {
            return v;
        }
        let Some(fallback) = self.fallback else {
            return v;
        };
        let w = lookup(
            self.db,
            self.project,
            fallback,
            name,
            Some((self.scope, &self.out.imports, &*self.seen)),
        );
        if w.candidates().is_empty() {
            return v;
        }
        self.frames = fallback;
        self.issue(
            crate::base::strict::OUTER_BLOCK_NAME,
            site.clone(),
            super::visible::outer_block_message(name),
        );
        w
    }

    fn first(&mut self, name: &Name, site: Site) -> Option<Vec<Def>> {
        let v = self.lookup_first(name, &site);
        let defs = v.candidates();
        // The index checks library names only; resolution owns every other
        // first segment, in context clauses too.
        if v.conflict {
            self.record(site.clone(), name, Res::Unresolved);
            if !self.checked {
                let message = conflict_message(self.db, name, &v.conflicting);
                self.issue(code::CONFLICT, site, message);
            }
            return None;
        }
        match defs.as_slice() {
            [] => {
                self.record(site.clone(), name, Res::Unresolved);
                if v.cycle {
                    self.issue(
                        crate::index::code::DEPENDENCY_CYCLE,
                        site,
                        format!("{name} cannot be resolved: what it denotes depends on itself"),
                    );
                } else if self.checked {
                    // The index reports a first segment it checked.
                } else if name.as_str() == "work"
                    && unit_kind(self.db, self.scope.arena.unit()) == Some(UnitKind::Context)
                {
                    // The index reports WORK in a context declaration
                    // (DT0212).
                } else if v.later {
                    self.issue(
                        code::BEFORE_DECLARATION,
                        site,
                        format!("{name} is used before its declaration"),
                    );
                } else if !v.unknown {
                    self.issue(code::UNDECLARED, site, format!("{name} is not declared"));
                }
                None
            }
            [one] => {
                self.record(site, name, Res::Def(one.clone()));
                Some(defs)
            }
            _ => {
                self.record(site, name, Res::Overloaded(defs.clone().into()));
                Some(defs)
            }
        }
    }

    fn use_name(&mut self, segs: &[Seg], site: &dyn Fn(u32) -> Site) {
        let Some(Seg::Name(first)) = segs.first() else {
            return;
        };
        let Some(mut defs) = self.first(first, site(0)) else {
            return;
        };
        // The index has checked the unit selected from a library in a
        // context clause, and what a unit it checked selects.
        let from_library = matches!(defs.as_slice(), [Def::Library(_)]);
        self.first_library = from_library;
        let index_checks = self.context && (from_library || self.checked);
        // The segment after the name of that unit, which must be a package.
        let after_unit = if from_library { 2 } else { 1 };
        let last = segs.len() - 1;
        for (k, seg) in segs.iter().enumerate().skip(1) {
            let single = (defs.len() == 1).then(|| defs[0].clone());
            match seg {
                Seg::All => {
                    if k != last {
                        return;
                    }
                    match &single {
                        Some(Def::Library(lib)) => self.push(ImportKind::LibraryAll(lib.clone())),
                        Some(def) => match container_of(self.db, self.project, def) {
                            Some(c) => {
                                if self.names_own_package(&c, site(0)) || self.on_cycle(&c) {
                                    return;
                                }
                                if !self.self_import(&c, site(0)) {
                                    self.uninstantiated(&c, site(k as u32 - 1));
                                }
                                if exports(self.db, self.project, c.clone()).broken {
                                    self.push(ImportKind::Unknown(None));
                                } else {
                                    self.push(ImportKind::All(c));
                                }
                            }
                            // A context clause's unit is checked by the index.
                            None if index_checks && k == after_unit => {}
                            None => {
                                let message =
                                    format!("{} is not a package or library", what(self.db, def));
                                self.issue(code::NOT_SELECTABLE, site(k as u32 - 1), message);
                            }
                        },
                        None => {}
                    }
                    return;
                }
                Seg::Name(suffix) => {
                    let s = site(k as u32);
                    // The index checks the unit selected from a library in a
                    // context clause, but no member of a unit.
                    let quiet = self.context && from_library && k == 1;
                    let container = single
                        .as_ref()
                        .and_then(|d| container_of(self.db, self.project, d));
                    let library = matches!(single, Some(Def::Library(_)));
                    if !library
                        && container.is_none()
                        && (k == last || !self.names_construct(&defs, suffix))
                    {
                        self.record(s.clone(), suffix, Res::Unresolved);
                        if let Some(def) = &single
                            && !(index_checks && k == after_unit)
                        {
                            let message =
                                format!("{} is not a package or library", what(self.db, def));
                            self.issue(code::NOT_SELECTABLE, site(k as u32 - 1), message);
                        }
                        return;
                    }
                    // Nothing of a unit is selected from its own context
                    // clause: see [`Self::names_own_package`].
                    if self.context
                        && let Some(c) = &container
                        && self.own_unit(c)
                    {
                        self.record(s, suffix, Res::Unresolved);
                        return;
                    }
                    // The package's own declaration of the suffix, if
                    // visible here; the clause itself is the error.
                    if !self.context
                        && k == last
                        && let Some(c) = &container
                        && self.own_container(c)
                    {
                        let res = match select(self.db, self.project, self.frames, &defs, suffix) {
                            Selected::Defs(found) => match found.as_slice() {
                                [one] => Res::Def(one.clone()),
                                _ => Res::Overloaded(found.clone().into()),
                            },
                            _ => Res::Unresolved,
                        };
                        self.record(s, suffix, res);
                        self.names_own_package(c, site(0));
                        return;
                    }
                    let selected = select(self.db, self.project, self.frames, &defs, suffix);
                    match selected {
                        Selected::Defs(found) => {
                            let res = match found.as_slice() {
                                [one] => Res::Def(one.clone()),
                                _ => Res::Overloaded(found.clone().into()),
                            };
                            self.record(s, suffix, res);
                            if k == last {
                                match (&single, &container) {
                                    (Some(Def::Library(_)), _) => {
                                        if let [Def::Unit(u)] = found.as_slice() {
                                            self.push(ImportKind::Unit(*u, suffix.clone()));
                                        }
                                    }
                                    (_, Some(c)) => {
                                        if !self.self_import(c, site(0)) {
                                            self.uninstantiated(c, site(k as u32 - 1));
                                        }
                                        self.push(ImportKind::Item(c.clone(), suffix.clone()));
                                    }
                                    _ => {}
                                }
                                return;
                            }
                            defs = found;
                        }
                        Selected::Missing(what) => {
                            self.record(s.clone(), suffix, Res::Unresolved);
                            if !quiet {
                                let code = if library {
                                    crate::index::code::MISSING_UNIT
                                } else {
                                    code::NOT_IN_CONTAINER
                                };
                                self.issue(code, s, format!("{suffix} is not declared in {what}"));
                            }
                            return;
                        }
                        Selected::NotSelectable(message) => {
                            self.record(s.clone(), suffix, Res::Unresolved);
                            if !quiet {
                                self.issue(code::NOT_SELECTABLE, s, message);
                            }
                            return;
                        }
                        Selected::Deferred | Selected::Silent => {
                            self.record(s, suffix, Res::Unresolved);
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Whether `suffix` is selected from a construct around the clause that
    /// is no package: an entity, architecture, subprogram or labelled
    /// statement, which may declare the package the whole prefix of the use
    /// clause has to denote (LRM 8.3, 12.3, 12.4). A context clause stands
    /// outside its unit (LRM 13.1). In a configuration declaration 12.3
    /// extends the visibility by selection, but 8.3 does not allow this form
    /// of expanded name, and nothing is selected.
    fn names_construct(&self, prefix: &[Def], suffix: &Name) -> bool {
        !self.context
            && unit_kind(self.db, self.scope.arena.unit()) != Some(UnitKind::Configuration)
            && matches!(
                select(self.db, self.project, self.frames, prefix, suffix),
                Selected::Defs(_) | Selected::Missing(_)
            )
    }

    fn push(&mut self, kind: ImportKind) {
        match &kind {
            ImportKind::Library(l) => self
                .seen
                .libraries
                .entry(l.clone())
                .or_default()
                .push(self.pos),
            ImportKind::Unknown(None) => {
                self.seen.unknown_all.get_or_insert(self.pos);
            }
            ImportKind::Unknown(Some(n)) => {
                self.seen.unknown_items.entry(n.clone()).or_insert(self.pos);
            }
            _ => {}
        }
        self.out.imports.push(Import {
            pos: self.pos,
            kind,
        });
    }

    /// A use clause naming an uninstantiated package from outside it
    /// (LRM 12.4): only package instances may be used.
    fn uninstantiated(&mut self, c: &Container, site: Site) {
        // A package whose header has a generic map is an instance of itself
        // (LRM 4.7): only a generic package without one is uninstantiated.
        let generic = match c {
            Container::Unit(u) => {
                let it = items(self.db, Arena::Unit(*u));
                let tree = it.tree();
                unit_kind(self.db, *u) == Some(UnitKind::Package)
                    && !tree.has_generic_map(ItemTree::ROOT)
                    && tree.regions.first().is_some_and(|root| {
                        root.entries.iter().any(|e| {
                            matches!(e.kind, EntryKind::Interface(l)
                                if tree.region(l).owner
                                    == crate::hir::Owner::Interface(crate::hir::ListKind::Generic))
                        })
                    })
            }
            Container::Decl(k) => {
                let t = table(self.db, k.arena);
                let it = items(self.db, k.arena);
                t.find(k).is_some_and(|d| {
                    let decl = it.tree().decl(d);
                    matches!(decl.kind, DeclKind::Package { generic: true })
                        && !decl.region.is_some_and(|r| it.tree().has_generic_map(r))
                })
            }
        };
        if generic {
            self.issue(
                code::NOT_SELECTABLE,
                site,
                "an uninstantiated package cannot be named in a use clause".to_owned(),
            );
        }
    }

    /// A package naming itself in its own declarative part (DT0209).
    /// Whether it does.
    fn self_import(&mut self, c: &Container, site: Site) -> bool {
        let Arena::Unit(u) = self.scope.arena else {
            return false;
        };
        if self.context {
            return false;
        }
        let own = self.own_container(c);
        if own && unit_kind(self.db, u) != Some(UnitKind::PackageBody) {
            self.issue(
                code::SELF_IMPORT,
                site,
                "a package cannot use itself".to_owned(),
            );
        }
        // Inside the package or its body, its own items are visible anyway.
        own || self.within(c)
    }

    /// Whether `c` is the package the use clause is declared in, or a
    /// nested package naming itself from inside.
    fn own_container(&self, c: &Container) -> bool {
        let Arena::Unit(u) = self.scope.arena else {
            return false;
        };
        // An alias of a package is the package it denotes.
        let mut c = c.clone();
        for _ in 0..16 {
            match &c {
                Container::Decl(k)
                    if matches!(
                        table(self.db, k.arena)
                            .find(k)
                            .map(|d| items(self.db, k.arena).tree().decl(d).kind.clone()),
                        Some(DeclKind::Alias { .. })
                    ) =>
                {
                    match export_source_query(self.db, self.project, c.clone()) {
                        ExportSource::Alias(inner) => c = inner,
                        _ => break,
                    }
                }
                _ => break,
            }
        }
        match &c {
            Container::Unit(p) => *p == u,
            Container::Decl(k) => {
                let t = table(self.db, k.arena);
                let it = items(self.db, k.arena);
                t.find(k)
                    .and_then(|d| it.tree().decl(d).region)
                    .is_some_and(|r| {
                        k.arena == self.scope.arena && encloses(it.tree(), r, self.scope.region)
                    })
            }
        }
    }

    /// Whether `c` is the unit whose context clause or root region holds
    /// the use clause.
    fn own_unit(&self, c: &Container) -> bool {
        matches!((c, self.scope.arena), (Container::Unit(p), Arena::Unit(u)) if *p == u)
    }

    /// Whether `c` is a package unit on a naming cycle with the unit of the
    /// use clause: it makes nothing visible there (see [`super::cycles`]).
    fn on_cycle(&self, c: &Container) -> bool {
        matches!(c, Container::Unit(v)
            if super::cycles::mutual(self.db, self.project, self.scope.arena.unit(), *v))
    }

    /// A use clause naming the package it belongs to. Whether it does.
    ///
    /// In the unit's own context clause the unit is not yet in its library:
    /// it would have to be analysed before itself (LRM 13.5), which the
    /// index reports, and the clause selects nothing from it (LRM 12.3).
    /// In the package's declarative part (DT0209, reported here) its
    /// declarations are directly visible already, each from its end on
    /// (LRM 12.3), and the clause adds none. Either way nothing the package
    /// exports is read while resolving the package itself: those exports
    /// depend on that resolution, through the aliases it declares.
    fn names_own_package(&mut self, c: &Container, site: Site) -> bool {
        if self.context {
            return self.own_unit(c);
        }
        if !self.own_container(c) {
            return false;
        }
        self.self_import(c, site);
        self.own = true;
        true
    }

    /// Whether the use clause is inside the package `c` or its body.
    fn within(&self, c: &Container) -> bool {
        match (c, self.scope.arena) {
            (Container::Unit(p), Arena::Unit(u)) => {
                *p == u
                    || (unit_kind(self.db, u) == Some(UnitKind::PackageBody)
                        && super::scope::extended_unit(
                            self.db,
                            self.project,
                            u,
                            UnitKind::PackageBody,
                        ) == Some(*p))
            }
            (Container::Decl(k), arena) => k.arena == arena,
            _ => false,
        }
    }

    fn context_reference(&mut self, segs: &[Seg], site: &dyn Fn(u32) -> Site) {
        let [Seg::Name(lib), Seg::Name(name)] = segs else {
            return;
        };
        let v = self.lookup_first(lib, &site(0));
        let library = match v.candidates().as_slice() {
            [Def::Library(l)] => l.clone(),
            _ => {
                self.record(site(0), lib, Res::Unresolved);
                self.record(site(1), name, Res::Unresolved);
                self.push(ImportKind::Unknown(None));
                return;
            }
        };
        self.record(site(0), lib, Res::Def(Def::Library(library.clone())));
        let found = lookup_unit(
            self.db,
            self.project,
            library,
            Expect::Context,
            name.clone(),
            None,
        );
        let UnitLookup::Found(_, source) = found else {
            self.record(site(1), name, Res::Unresolved);
            self.push(ImportKind::Unknown(None));
            return;
        };
        self.record(site(1), name, Res::Def(Def::Unit(source)));
        let scope = ScopeId {
            arena: Arena::Unit(source),
            region: ItemTree::ROOT,
        };
        if scope == self.scope {
            return;
        }
        // A reference that would make this context declaration include
        // itself, which the index reports (DT0210): its expansion has no
        // end (LRM 13.4), so it makes nothing known visible.
        if context_reaches(self.db, self.project, source, self.scope.arena.unit()) {
            self.push(ImportKind::Unknown(None));
            return;
        }
        let inner = region_imports(self.db, self.project, scope);
        for import in &inner.imports {
            self.push(import.kind.clone());
        }
        let it = items(self.db, scope.arena);
        if let Some(root) = it.tree().regions.first() {
            for e in &root.entries {
                if let EntryKind::Library(l) = &e.kind {
                    self.push(ImportKind::Library(l.clone()));
                }
            }
        }
    }
}

/// Whether the context declaration `from` is `to` or references it,
/// directly or through other context declarations, as the references are
/// written. Read from item trees and unit lookups alone, so it never
/// depends on the imports it decides about.
fn context_reaches(db: &dyn Db, project: Project, from: UnitSource, to: UnitSource) -> bool {
    let mut stack = vec![from];
    let mut seen: crate::base::FastSet<UnitSource> = Default::default();
    while let Some(c) = stack.pop() {
        if c == to {
            return true;
        }
        if !seen.insert(c) {
            continue;
        }
        let it = items(db, Arena::Unit(c));
        let Some(root) = it.tree().regions.first() else {
            continue;
        };
        for clause in root.uses.iter().filter(|u| u.context) {
            for segs in clause.names.iter().flatten() {
                if let [Seg::Name(lib), Seg::Name(name)] = segs.as_slice()
                    && let UnitLookup::Found(_, s) = lookup_unit(
                        db,
                        project,
                        lib.clone(),
                        Expect::Context,
                        name.clone(),
                        None,
                    )
                {
                    stack.push(s);
                }
            }
        }
    }
    false
}

/// The frames of an item of a unit's context clause: the unit's own
/// context, then the context clause of the primary unit a secondary unit
/// extends (LRM 13.4). The primary unit's declarations are not visible
/// there: the declarative region they belong to begins after the context
/// clause.
fn context_chain(db: &dyn Db, project: Project, scope: ScopeId, pos: Pos) -> Vec<Frame> {
    let mut frames = vec![Frame { scope, pos }];
    if let Arena::Unit(u) = scope.arena
        && let Some(kind) = unit_kind(db, u)
        && let Some(primary) = super::scope::extended_unit(db, project, u, kind)
    {
        let end = table(db, Arena::Unit(primary)).context_end;
        frames.push(Frame::new(Arena::Unit(primary), ItemTree::ROOT, end));
    }
    frames
}

/// Why the simple name `name`, for which a lookup gave `v`, denotes nothing
/// at its place: the code and message to report. `None` when it denotes
/// something, or when only a use clause that failed, already reported, might
/// declare it.
pub(crate) fn undenoted(
    db: &dyn Db,
    name: &Name,
    v: &super::Visible,
) -> Option<(&'static str, String)> {
    if v.conflict {
        return Some((code::CONFLICT, conflict_message(db, name, &v.conflicting)));
    }
    if !v.candidates().is_empty() {
        return None;
    }
    if v.cycle {
        return Some((
            crate::index::code::DEPENDENCY_CYCLE,
            format!("{name} cannot be resolved: what it denotes depends on itself"),
        ));
    }
    if v.later {
        return Some((
            code::BEFORE_DECLARATION,
            format!("{name} is used before its declaration"),
        ));
    }
    (!v.unknown).then(|| (code::UNDECLARED, format!("{name} is not declared")))
}

/// What a type mark has to denote.
pub(super) const TYPE_MARK: &str = "a type or subtype";

/// Whether a declaration of the kind `kind` can be what a type mark denotes.
/// Typing judges what an alias is of.
pub(super) fn is_type_mark(kind: Option<&DeclKind>) -> bool {
    matches!(
        kind,
        Some(
            DeclKind::Type(_)
                | DeclKind::Subtype
                | DeclKind::InterfaceType
                | DeclKind::Alias { .. }
        )
    )
}

/// The code and message for the name `name` of `def` where the place needs
/// `expected`.
pub(super) fn wrong_kind(
    db: &dyn Db,
    name: &Name,
    def: &Def,
    expected: &str,
) -> (&'static str, String) {
    let denoted = what(db, def);
    (
        code::WRONG_KIND,
        format!("{name} denotes {denoted}, not {expected}"),
    )
}

/// Why the type mark `name`, for which name resolution has `res`, is an error:
/// the code and message to report. `None` when it denotes nothing, or when a
/// declaration it denotes can be a type.
pub(crate) fn no_type_mark(db: &dyn Db, name: &Name, res: &Res) -> Option<(&'static str, String)> {
    let defs = match res {
        Res::Def(d) => std::slice::from_ref(d),
        Res::Overloaded(ds) => ds,
        _ => return None,
    };
    let fits = |d: &Def| is_type_mark(decl_kind(db, d).as_ref());
    let first = defs.first()?;
    (!defs.iter().any(fits)).then(|| wrong_kind(db, name, first, TYPE_MARK))
}

/// The message of a conflict between declarations that use clauses make
/// potentially visible: the first few, by their full names.
pub(crate) fn conflict_message(db: &dyn Db, name: &Name, defs: &[Def]) -> String {
    const SHOWN: usize = 4;
    let mut list: Vec<String> = defs
        .iter()
        .map(|d| {
            let kind = super::report::kind_word(db, d);
            format!(
                "{kind} {}",
                super::report::describe(db, d, name)
                    .split('@')
                    .next()
                    .unwrap_or("")
            )
        })
        .collect();
    list.sort();
    list.dedup();
    let more = list.len().saturating_sub(SHOWN);
    list.truncate(SHOWN);
    if more > 0 {
        list.push(format!("{more} more"));
    }
    let text = match list.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => list.join(""),
    };
    format!("{name} is ambiguous: use clauses make {text} visible, which hide each other")
}

/// Whether `outer` is `inner` or one of its ancestors.
fn encloses(tree: &ItemTree, outer: RegionId, inner: RegionId) -> bool {
    let mut r = Some(inner);
    let mut guard = 0;
    while let Some(x) = r {
        if x == outer {
            return true;
        }
        guard += 1;
        if guard > 4096 {
            return false;
        }
        r = tree.region(x).parent;
    }
    false
}
