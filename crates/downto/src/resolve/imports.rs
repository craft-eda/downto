//! Names visible by selection in packages, and the use clauses and context
//! references of each region (LRM 12.4, 13.4).
use super::data::{decl_target, instance_target, items, unit_kind};
use super::scope::{Frame, chain};
use super::table::{ItemDef, table};
use super::visible::{
    Selected, alias_members, container_of, item_def, lookup, resolve_path, select, what,
};
use super::{Arena, Def, Issue, NameUse, Pos, Res, ScopeId, Site, code};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{DeclKind, EntryKind, ItemTree, RegionId, Seg};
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

/// The names a container makes visible by selection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exports {
    pub names: BTreeMap<Name, Vec<Def>>,
    /// Per type designator, the enumeration literals, physical units and
    /// implicit operations a use clause naming the type also makes visible.
    pub extras: BTreeMap<Name, BTreeMap<Name, Vec<Def>>>,
}

pub(crate) fn exports(db: &dyn Db, project: Project, c: Container) -> Arc<Exports> {
    exports_query(db, project, c)
}

#[salsa::tracked(returns(clone), cycle_result = exports_cycle)]
pub fn exports_query(db: &dyn Db, project: Project, c: Container) -> Arc<Exports> {
    db.note_execution("exports");
    Arc::new(compute_exports(db, project, &c).unwrap_or_default())
}

fn exports_cycle(_db: &dyn Db, _id: salsa::Id, _project: Project, _c: Container) -> Arc<Exports> {
    Arc::default()
}

fn compute_exports(db: &dyn Db, project: Project, c: &Container) -> Option<Exports> {
    match c {
        Container::Unit(u) => match unit_kind(db, *u)? {
            UnitKind::Package => Some(region_exports(db, project, Arena::Unit(*u), ItemTree::ROOT)),
            UnitKind::PackageInstance => {
                let path = instance_target(db, *u)?;
                let frame = Frame::new(Arena::Unit(*u), ItemTree::ROOT, Pos::END);
                let target = resolve_path(db, project, frame, &path)?;
                let inner = container_of(db, project, &target)?;
                (inner != *c).then(|| instantiate(db, project, c, &inner))
            }
            _ => None,
        },
        Container::Decl(k) => {
            let t = table(db, k.arena);
            let d = t.find(k)?;
            let it = items(db, k.arena);
            let decl = it.tree().decl(d);
            match decl.kind {
                DeclKind::Package { .. } => {
                    let e = region_exports(db, project, k.arena, decl.region?);
                    Some(match &k.instance {
                        Some(i) => seen_through(e, i),
                        None => e,
                    })
                }
                DeclKind::PackageInstance
                | DeclKind::InterfacePackage { .. }
                | DeclKind::Alias { .. } => {
                    let path = decl_target(db, k.arena, d)?;
                    let (region, pos) = t.at.get(d.0 as usize).copied()?;
                    let target =
                        resolve_path(db, project, Frame::new(k.arena, region, pos), &path)?;
                    let inner = container_of(db, project, &target)?;
                    if inner == *c {
                        return None;
                    }
                    Some(if matches!(decl.kind, DeclKind::Alias { .. }) {
                        (*exports(db, project, inner)).clone()
                    } else {
                        instantiate(db, project, c, &inner)
                    })
                }
                _ => None,
            }
        }
    }
}

/// The exports of the uninstantiated package `inner` as seen through the
/// instance or interface package `c`.
fn instantiate(db: &dyn Db, project: Project, c: &Container, inner: &Container) -> Exports {
    let depth = match inner {
        Container::Unit(_) => 0,
        Container::Decl(k) => k.region.len() as u32 + 1,
    };
    let instance = Arc::new(super::Instance {
        container: c.clone(),
        depth,
    });
    seen_through((*exports(db, project, inner.clone())).clone(), &instance)
}

/// Mark the declarations of an uninstantiated package as seen through an
/// instance.
fn seen_through(mut e: Exports, instance: &Arc<super::Instance>) -> Exports {
    let mark = |defs: &mut Vec<Def>| {
        for d in defs {
            if let Def::Decl(k) | Def::Implicit(k) = d
                && k.instance.is_none()
            {
                k.instance = Some(instance.clone());
            }
        }
    };
    for defs in e.names.values_mut() {
        mark(defs);
    }
    for extra in e.extras.values_mut() {
        for defs in extra.values_mut() {
            mark(defs);
        }
    }
    e
}

/// The declarations of one region, as seen by selection.
fn region_exports(db: &dyn Db, project: Project, arena: Arena, region: RegionId) -> Exports {
    let t = table(db, arena);
    let it = items(db, arena);
    let tree = it.tree();
    let mut out = Exports::default();
    let lookup = t.lookup.get(region.0 as usize).copied().unwrap_or(region);
    for (name, list) in &t.region(lookup).names {
        for item in list {
            if matches!(item.def, ItemDef::Library(_) | ItemDef::Unit) {
                continue;
            }
            if let Some(def) = item_def(db, arena, item) {
                out.names.entry(name.clone()).or_default().push(def);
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
    // Literals, units and implicit operations of each type.
    for (name, list) in &t.region(lookup).names {
        for item in list {
            let (ItemDef::Decl(d) | ItemDef::Implicit(d)) = item.def else {
                continue;
            };
            let decl = tree.decl(d);
            let owner_type = match (&item.def, &decl.kind) {
                (ItemDef::Implicit(_), _) => Some(d),
                (_, DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. }) => tree
                    .decls
                    .iter()
                    .position(|x| x.src == decl.src && matches!(x.kind, DeclKind::Type(_)))
                    .map(|i| crate::hir::DeclId(i as u32)),
                _ => None,
            };
            let Some(ty) = owner_type else { continue };
            let Some(type_name) = tree.decl(ty).name.clone() else {
                continue;
            };
            if let Some(def) = item_def(db, arena, item) {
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
    pub uses: Vec<NameUse>,
    pub issues: Vec<Issue>,
}

/// The imports of every use clause and context reference of a region.
pub(crate) fn region_imports(db: &dyn Db, project: Project, scope: ScopeId) -> Arc<RegionImports> {
    let n = table(db, scope.arena).region(scope.region).uses.len() as u32;
    region_imports_query(db, project, scope, n)
}

/// The imports visible at `pos` of a region: those of the use clauses
/// before it. Resolving a name inside the region's declarative part never
/// needs the clauses after the name, so a use clause can name an alias or
/// a package instance declared before it in the same region without
/// depending on itself.
pub(crate) fn imports_before(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
) -> Arc<RegionImports> {
    let t = table(db, scope.arena);
    let uses = &t.region(scope.region).uses;
    let n = uses.partition_point(|(p, _)| *p < pos) as u32;
    region_imports_query(db, project, scope, n)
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
    let uses = t.region(scope.region).uses.clone();
    for (pos, index) in uses.into_iter().take(upto as usize) {
        let Some(clause) = region.uses.get(index as usize) else {
            continue;
        };
        let context = in_context_clause(index);
        let frames = chain(db, project, Frame { scope, pos });
        for (ni, segs) in clause.names.iter().enumerate() {
            let Some(segs) = segs else { continue };
            let site = |seg: u32| Site::Use {
                scope,
                clause: index,
                name: ni as u32,
                seg,
            };
            let mut use_clause = UseClause {
                db,
                project,
                scope,
                frames: &frames,
                pos,
                context,
                out: &mut out,
            };
            if clause.context {
                use_clause.context_reference(segs, &site);
            } else {
                use_clause.use_name(segs, &site);
            }
        }
    }
    Arc::new(out)
}

fn imports_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _upto: u32,
) -> Arc<RegionImports> {
    Arc::default()
}

struct UseClause<'a> {
    db: &'a dyn Db,
    project: Project,
    scope: ScopeId,
    frames: &'a [Frame],
    pos: Pos,
    /// An item of a unit's context clause: the index has reported its
    /// library and unit names already.
    context: bool,
    out: &'a mut RegionImports,
}

impl UseClause<'_> {
    fn record(&mut self, site: Site, name: &Name, res: Res) {
        self.out.uses.push(NameUse {
            site,
            name: name.clone(),
            res,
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

    fn first(&mut self, name: &Name, site: Site) -> Option<Vec<Def>> {
        let v = lookup(
            self.db,
            self.project,
            self.frames,
            name,
            Some((self.scope, &self.out.imports)),
        );
        let defs = v.candidates();
        if v.conflict {
            self.record(site.clone(), name, Res::Unresolved);
            if !self.context {
                self.issue(
                    code::CONFLICT,
                    site,
                    format!("{name} is made visible by more than one use clause"),
                );
            }
            return None;
        }
        match defs.as_slice() {
            [] => {
                self.record(site.clone(), name, Res::Unresolved);
                if v.later {
                    self.issue(
                        code::BEFORE_DECLARATION,
                        site,
                        format!("{name} is used before its declaration"),
                    );
                } else if !self.context {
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
                                if !self.self_import(&c, site(0)) {
                                    self.uninstantiated(&c, site(k as u32 - 1));
                                }
                                self.push(ImportKind::All(c));
                            }
                            // A context clause's unit is checked by the index.
                            None if self.context && k == 2 => {}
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
                    // A context clause's unit name is checked by the index.
                    let quiet = self.context && k == 1;
                    let container = single
                        .as_ref()
                        .and_then(|d| container_of(self.db, self.project, d));
                    let library = matches!(single, Some(Def::Library(_)));
                    if !library && container.is_none() {
                        self.record(s.clone(), suffix, Res::Unresolved);
                        if let Some(def) = &single
                            && !quiet
                        {
                            let message =
                                format!("{} is not a package or library", what(self.db, def));
                            self.issue(code::NOT_SELECTABLE, site(k as u32 - 1), message);
                        }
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

    fn push(&mut self, kind: ImportKind) {
        self.out.imports.push(Import {
            pos: self.pos,
            kind,
        });
    }

    /// A use clause naming an uninstantiated package from outside it
    /// (LRM 12.4): only package instances may be used.
    fn uninstantiated(&mut self, c: &Container, site: Site) {
        let generic = match c {
            Container::Unit(u) => {
                unit_kind(self.db, *u) == Some(UnitKind::Package)
                    && items(self.db, Arena::Unit(*u))
                        .tree()
                        .regions
                        .first()
                        .is_some_and(|root| {
                            root.entries.iter().any(|e| {
                                matches!(e.kind, EntryKind::Interface(l)
                                    if items(self.db, Arena::Unit(*u)).tree().region(l).owner
                                        == crate::hir::Owner::Interface(crate::hir::ListKind::Generic))
                            })
                        })
            }
            Container::Decl(k) => {
                let t = table(self.db, k.arena);
                let it = items(self.db, k.arena);
                t.find(k).is_some_and(|d| {
                    matches!(it.tree().decl(d).kind, DeclKind::Package { generic: true })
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
        let own = match c {
            Container::Unit(p) => *p == u,
            Container::Decl(k) => {
                // A nested package naming itself from inside.
                let t = table(self.db, k.arena);
                let it = items(self.db, k.arena);
                t.find(k)
                    .and_then(|d| it.tree().decl(d).region)
                    .is_some_and(|r| {
                        k.arena == self.scope.arena && encloses(it.tree(), r, self.scope.region)
                    })
            }
        };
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
        let v = lookup(
            self.db,
            self.project,
            self.frames,
            lib,
            Some((self.scope, &self.out.imports)),
        );
        let library = match v.candidates().as_slice() {
            [Def::Library(l)] => l.clone(),
            _ => {
                self.record(site(0), lib, Res::Unresolved);
                self.record(site(1), name, Res::Unresolved);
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
