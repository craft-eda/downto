//! Package instances elaborated where they are declared (LRM 1076-2008
//! 4.9, 14.4.2.9), and the instances generic packages denote (6.5.5,
//! 14.3.3.5).
//!
//! Static evaluation gives an instance what its actuals give it without a
//! hierarchy ([`super::instance`]). Elaboration knows the generics of the
//! enclosing block, the package each generic package denotes and the value
//! of each deferred constant, so an instance that waits for one of them is
//! elaborated again there: its generics in turn, then its declarations,
//! then those of its body, each that static evaluation gave a value
//! keeping it. The result, an [`ElabPackage`], is bound in the environment
//! of the block by the name of the instance.
//!
//! A generic package of a design entity or block denotes the instance its
//! actual names. An instance of a library package is passed by name, any
//! other as its [`ElabPackage`]: the names of the enclosing design entity
//! mean nothing in the header of another, or something else in one that
//! instantiates itself, so its parts are named through the generic package
//! instead ([`place`]).
use super::direct::{Cx, Ev, Own, Slot};
use super::env::{Env, Meter, needs_elaboration, waits_for_object};
use super::home::{AtHome, block_operation};
use super::instance::{
    InNested, InstanceInfo, closed, instance_info, instance_values, subprogram_site, unknown_info,
};
use super::{ArenaValues, Const, DeclVal, Loc, Stop, Why};
use crate::base::FastMap;
use crate::db::{Db, Project};
use crate::hir::{self, Actual as HirActual, DeclData, DeclId, DeclKind, ExprId};
use crate::index::UnitKind;
use crate::resolve::{Arena, Container, DeclKey, Instance};
use crate::ty::{self, Associated, Shape, association, generic_map, unknown_formal};
use std::rc::Rc;
use std::sync::Arc;

/// The package a generic package denotes, or a package instance bound in
/// an environment.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum PackageActual {
    /// One whose name means the same everywhere and whose values static
    /// evaluation gives.
    Named(Container),
    Elaborated(Arc<ElabPackage>),
    /// One of a block, by its name there, whose values static evaluation
    /// gives, with its home: a call of its subprograms needs the block.
    Block(Container, Arc<ElabPackage>),
}

impl PackageActual {
    fn of(p: Arc<ElabPackage>) -> Self {
        match &p.origin {
            Some(c) if p.named => Self::Block(c.clone(), p),
            _ => Self::Elaborated(p),
        }
    }

    /// The package instance it is.
    pub(crate) fn container(&self) -> Option<Container> {
        match self {
            Self::Named(c) | Self::Block(c, _) => Some(c.clone()),
            Self::Elaborated(p) => p.origin.clone(),
        }
    }
}

/// A package instance elaborated with the values its actuals have where it
/// is declared.
#[derive(Debug)]
pub(crate) struct ElabPackage {
    hash: u64,
    /// The instance, with the values elaboration gave its generics.
    pub(super) info: Arc<InstanceInfo>,
    spec: Arc<ArenaValues>,
    body: Option<Arc<ArenaValues>>,
    /// The packages that belong to it: the actuals of its generic packages,
    /// where they are passed with it, and the instances declared in it.
    parts: Vec<(DeclKey, Arc<ElabPackage>)>,
    /// Whether its code reads declarations of a block it is passed out of,
    /// so that none of its subprograms runs elsewhere.
    pub(super) opaque: bool,
    /// The block that declares it, where it is passed out of that block and
    /// a call of one of its subprograms needs it.
    pub(super) home: Option<AtHome>,
    /// Whether it was passed out of the block that declares it.
    carried: bool,
    /// Whether it is that of a [`PackageActual::Block`].
    named: bool,
    /// The instance it is where it is declared, whatever name it is bound
    /// to since.
    origin: Option<Container>,
}

impl PartialEq for ElabPackage {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
            || self.hash == o.hash
                && self.info == o.info
                && self.spec == o.spec
                && self.body == o.body
                && self.parts == o.parts
                && self.opaque == o.opaque
                && self.home == o.home
                && self.carried == o.carried
                && self.named == o.named
                && self.origin == o.origin
    }
}

impl Eq for ElabPackage {}

impl std::hash::Hash for ElabPackage {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

impl ElabPackage {
    fn new(
        info: Arc<InstanceInfo>,
        spec: Arc<ArenaValues>,
        body: Option<Arc<ArenaValues>>,
        parts: Vec<(DeclKey, Arc<ElabPackage>)>,
        opaque: bool,
    ) -> Arc<Self> {
        Arc::new(Self::of(info, spec, body, parts, opaque))
    }

    fn of(
        info: Arc<InstanceInfo>,
        spec: Arc<ArenaValues>,
        body: Option<Arc<ArenaValues>>,
        parts: Vec<(DeclKey, Arc<ElabPackage>)>,
        opaque: bool,
    ) -> Self {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (&info, &spec, &body, &parts, opaque).hash(&mut h);
        let origin = info.shape.as_ref().map(|s| s.inst.container.clone());
        Self {
            hash: h.finish(),
            info,
            spec,
            body,
            parts,
            opaque,
            home: None,
            carried: false,
            named: false,
            origin,
        }
    }

    fn set_home(&mut self, home: Option<AtHome>) {
        if let Some(h) = &home {
            use std::hash::{Hash, Hasher};
            let mut s = std::hash::DefaultHasher::new();
            (self.hash, h).hash(&mut s);
            self.hash = s.finish();
        }
        self.home = home;
    }

    /// Whether the subprogram `k`, the actual of one of its generic
    /// subprograms, runs where the package is.
    pub(super) fn runs(&self, db: &dyn Db, k: &DeclKey) -> bool {
        !self.carried || library_key(db, k)
    }

    /// The values of `arena`, the arena of its declaration or its body.
    pub(super) fn values(&self, arena: Arena) -> Option<&Arc<ArenaValues>> {
        let shape = self.info.shape.as_ref()?;
        if arena == shape.spec {
            Some(&self.spec)
        } else if Some(arena) == shape.body {
            self.body.as_ref()
        } else {
            None
        }
    }

    /// Whether a declaration of it, or of a package that belongs to it, has no
    /// value.
    pub(super) fn lacks_values(&self) -> bool {
        let of = |v: &ArenaValues| v.decls.iter().any(super::instance::lacking);
        of(&self.spec)
            || self.body.as_deref().is_some_and(of)
            || self.parts.iter().any(|(_, p)| p.lacks_values())
    }

    /// The instance as the block that declares it names it, or as the
    /// generic package it is bound to is named.
    pub(crate) fn site(&self) -> Option<&Container> {
        self.info.shape.as_ref().map(|s| &s.inst.container)
    }

    /// How many declarations it has.
    pub(super) fn size(&self) -> usize {
        let of = |v: &ArenaValues| v.decls.len();
        let parts: usize = self.parts.iter().map(|(_, p)| p.size()).sum();
        of(&self.spec) + self.body.as_deref().map_or(0, of) + parts
    }

    /// The value of its generic constant, or the subtype of its generic
    /// type, `k`, a key of the uninstantiated package.
    pub(crate) fn generic(&self, db: &dyn Db, k: &DeclKey) -> Option<&DeclVal> {
        let (file, ast, body) = crate::infer::split(k.arena);
        let d = crate::resolve::table_query(db, file, ast, body).find(k)?;
        let found = self.info.values.iter().find(|(x, _)| *x == d);
        found.map(|(_, v)| v)
    }

    /// The package its generic package `k` denotes.
    pub(crate) fn generic_package(&self, k: &DeclKey) -> Option<PackageActual> {
        if let Some(p) = self.part(k) {
            return Some(PackageActual::of(p.clone()));
        }
        let found = self.info.packages.iter().find(|(x, _)| x == k);
        found.map(|(_, c)| PackageActual::Named(c.clone()))
    }

    /// The package that belongs to it as `k`.
    fn part(&self, k: &DeclKey) -> Option<&Arc<ElabPackage>> {
        self.parts.iter().find(|(p, _)| p == k).map(|(_, e)| e)
    }
}

/// `p` named `site`, and each package that belongs to it, named through
/// `site`.
fn place(p: &Arc<ElabPackage>, site: &Container, out: &mut Vec<(Container, Arc<ElabPackage>)>) {
    let Some(shape) = &p.info.shape else {
        return;
    };
    if shape.inst.container == *site {
        out.push((site.clone(), p.clone()));
        for (k, part) in &p.parts {
            place(part, &through(k, &shape.inst), out);
        }
        return;
    }
    let old = Some(&shape.inst.container);
    let inst = Arc::new(Instance::new(site.clone(), shape.inst.depth));
    let mut info = (*p.info).clone();
    for (f, c) in &mut info.packages {
        if p.part(f).is_some() {
            *c = through(f, &inst);
        }
    }
    info.shape = Some(Shape {
        inst: inst.clone(),
        ..shape.clone()
    });
    let at = out.len();
    let mut parts = Vec::with_capacity(p.parts.len());
    for (k, part) in &p.parts {
        // An instance declared in this one is seen through it, and so is
        // one whose uninstantiated package this one declares (LRM 4.9).
        let mut inner = (*part.info).clone();
        for o in [&mut inner.outer, &mut inner.within] {
            if o.as_ref() == old {
                *o = Some(site.clone());
            }
        }
        let part = Arc::new(ElabPackage {
            hash: part.hash,
            info: Arc::new(inner),
            spec: part.spec.clone(),
            body: part.body.clone(),
            parts: part.parts.clone(),
            opaque: part.opaque,
            home: part.home.clone(),
            carried: part.carried,
            named: part.named,
            origin: part.origin.clone(),
        });
        let first = out.len();
        place(&part, &through(k, &inst), out);
        if let Some((_, placed)) = out.get(first) {
            parts.push((k.clone(), placed.clone()));
        }
    }
    let mut placed = ElabPackage::of(
        Arc::new(info),
        p.spec.clone(),
        p.body.clone(),
        parts,
        p.opaque,
    );
    placed.carried = p.carried;
    placed.named = p.named;
    placed.origin = p.origin.clone();
    placed.set_home(p.home.clone());
    out.insert(at, (site.clone(), Arc::new(placed)));
}

/// `p` as an instance of a design entity has it that the block of `p`
/// passed it to: each home is one instance further up.
fn below(p: &Arc<ElabPackage>) -> Arc<ElabPackage> {
    let parts: Vec<_> = (p.parts.iter())
        .map(|(k, part)| (k.clone(), below(part)))
        .collect();
    if p.home.is_none()
        && parts
            .iter()
            .zip(&p.parts)
            .all(|(a, b)| Arc::ptr_eq(&a.1, &b.1))
    {
        return p.clone();
    }
    let mut out = ElabPackage::of(
        p.info.clone(),
        p.spec.clone(),
        p.body.clone(),
        parts,
        p.opaque,
    );
    out.carried = p.carried;
    out.named = p.named;
    out.origin = p.origin.clone();
    out.set_home(p.home.clone().map(|h| AtHome { up: h.up + 1, ..h }));
    Arc::new(out)
}

/// The declaration `k` of an uninstantiated package seen through `inst`.
fn through(k: &DeclKey, inst: &Arc<Instance>) -> Container {
    Container::Decl(DeclKey {
        instance: Some(inst.clone()),
        ..k.clone()
    })
}

/// Whether the declarations of `arena` belong to a library package, so
/// that their names mean the same in every block.
pub(super) fn library_arena(db: &dyn Db, arena: Arena) -> bool {
    crate::resolve::unit_id(db, arena.unit()).is_some_and(|i| {
        matches!(
            i.kind,
            UnitKind::Package | UnitKind::PackageBody | UnitKind::PackageInstance
        )
    })
}

/// `k` and the package instances it is seen through, each declared in the
/// next, from the inside out.
pub(super) fn around(k: &DeclKey) -> impl Iterator<Item = &DeclKey> {
    std::iter::successors(Some(k), |k| match &k.instance.as_ref()?.container {
        Container::Decl(k) => Some(k),
        Container::Unit(_) => None,
    })
}

/// Whether `k` is declared in a library package or an instance of one.
pub(crate) fn library_key(db: &dyn Db, k: &DeclKey) -> bool {
    around(k).all(|k| library_arena(db, k.arena))
}

/// Whether `c` is a library package or is declared in one.
pub(super) fn library_level(db: &dyn Db, c: &Container) -> bool {
    match c {
        Container::Unit(_) => true,
        Container::Decl(k) => library_key(db, k),
    }
}

/// Whether the package or package body `u` is uninstantiated.
pub(super) fn generic_unit(db: &dyn Db, project: Project, u: crate::index::UnitSource) -> bool {
    use crate::index::{Expect, UnitLookup, lookup_unit};
    let Some(id) = crate::resolve::unit_id(db, u) else {
        return false;
    };
    if id.kind != UnitKind::PackageBody {
        return crate::resolve::uninstantiated_unit(db, u);
    }
    match lookup_unit(
        db,
        project,
        id.library,
        Expect::PackageLike,
        id.primary,
        None,
    ) {
        UnitLookup::Found(_, p) => crate::resolve::uninstantiated_unit(db, p),
        _ => false,
    }
}

/// Whether the code of an instance passed out of its block reads what is
/// around it: the instance that declares it, unless that is `outer`, passed
/// with it, and the one its uninstantiated package is seen through. That of
/// a library package reads only its generics (LRM 12.3), so the first
/// matters to the subprograms among their actuals alone, but for a relative
/// pathname, which starts at the instance (LRM 8.7).
fn closed_code(
    db: &dyn Db,
    project: Project,
    info: &InstanceInfo,
    outer: Option<&Container>,
) -> bool {
    let local = |c: &Option<Container>| {
        c.as_ref()
            .is_some_and(|c| Some(c) != outer && !library_level(db, c))
    };
    local(&info.outer) && !info.subprograms.is_empty()
        || local(&info.within)
        || info
            .shape
            .as_ref()
            .is_some_and(|s| !library_arena(db, s.spec) || relative_names(db, project, s))
}

/// Whether the package or package body of `s`, a library package, has an
/// external name with a relative pathname.
fn relative_names(db: &dyn Db, project: Project, s: &Shape) -> bool {
    use crate::hir::{BodyId, Expr, ExternalPath, PathKind};
    *super::project_externals_query(db, project)
        && [Some(s.spec), s.body].into_iter().flatten().any(|a| {
            let (Arena::Unit(u) | Arena::Body(BodyId::Concurrent(u))) = a else {
                return false;
            };
            let relative = |e: &Expr| {
                matches!(
                    e,
                    Expr::External {
                        path: ExternalPath {
                            kind: PathKind::Relative(_),
                            ..
                        },
                        ..
                    }
                )
            };
            super::unit_arenas(db, u).into_iter().any(|a| {
                super::arena_externals(db, a)
                    && match a {
                        Arena::Unit(u) => hir::decl_exprs(db, u).exprs.iter().any(relative),
                        Arena::Body(b) => hir::body(db, b).exprs.iter().any(relative),
                    }
            })
        })
}

/// Whether a call of a subprogram of that instance needs the block that
/// declares it, for its own code or for a subprogram associated with one of
/// its generics.
fn reads_block(
    db: &dyn Db,
    project: Project,
    info: &InstanceInfo,
    outer: Option<&Container>,
) -> bool {
    closed_code(db, project, info, outer)
        || info.subprograms.iter().any(|(_, o)| block_operation(db, o))
}

/// Whether elaboration may give a value static evaluation left out.
pub(super) fn waits(v: &DeclVal) -> bool {
    needs_elaboration(v)
        || waits_for_object(v)
        || matches!(
            v,
            // A package that declares only subprograms may have nothing else
            // that waits for a constant of the subprogram that declares the
            // instance.
            DeclVal::Constant(Err(Stop::NotStatic(
                Why::Instance | Why::Generate | Why::Subprogram
            ))) | DeclVal::Subtype(Err(Stop::NotStatic(
                Why::Instance | Why::Generate | Why::Subprogram
            ))) | DeclVal::Object(Err(Stop::NotStatic(Why::Generate)))
        )
}

impl Env {
    /// Whether any package is bound here or in an enclosing block.
    pub(super) fn has_packages(&self) -> bool {
        let mut env = self;
        loop {
            if !env.packages.is_empty() {
                return true;
            }
            match env.parent.as_deref() {
                Some(p) => env = p,
                None => return env.around.as_ref().is_some_and(|l| l.has_packages()),
            }
        }
    }

    /// What the package `c` is bound to, here or in an enclosing block.
    pub(super) fn package(&self, c: &Container) -> Option<&PackageActual> {
        let mut env = self;
        loop {
            if let Some(p) = env.packages.get(c) {
                return Some(p);
            }
            match env.parent.as_deref() {
                Some(p) => env = p,
                None => return env.around.as_ref()?.package(c),
            }
        }
    }

    /// Bind the package `site`, and what belongs to it, to `actual`.
    pub(crate) fn bind_package(&mut self, site: Container, actual: &PackageActual) {
        match actual {
            PackageActual::Named(_) => {
                self.packages.insert(site, actual.clone());
            }
            PackageActual::Elaborated(p) | PackageActual::Block(_, p) => {
                let mut out = Vec::new();
                place(p, &site, &mut out);
                for (c, p) in out {
                    self.homes |= p.home.is_some();
                    self.packages.insert(c, PackageActual::Elaborated(p));
                }
            }
        }
    }

    /// [`Self::bind_package`] in the outermost block of an instance of a
    /// design entity, passed by the instance above it.
    pub(crate) fn bind_passed(&mut self, site: Container, actual: &PackageActual) {
        match actual {
            PackageActual::Elaborated(p) | PackageActual::Block(_, p) => {
                self.bind_package(site, &PackageActual::Elaborated(below(p)));
            }
            PackageActual::Named(_) => self.bind_package(site, actual),
        }
    }

    /// Whether a package with a home is bound here or in an enclosing block.
    pub(super) fn has_homes(&self) -> bool {
        let mut env = self;
        loop {
            if env.homes || env.around.as_ref().is_some_and(|l| l.has_homes()) {
                return true;
            }
            match env.parent.as_deref() {
                Some(p) => env = p,
                None => return false,
            }
        }
    }
}

/// The actual of the generic package `c` of a package instance that `env`
/// binds, seen through that instance.
fn formal_actual(env: &Env, c: &Container) -> Option<Container> {
    let Container::Decl(k) = c else {
        return None;
    };
    let j = k.instance.as_ref()?;
    let Some(PackageActual::Elaborated(p)) = env.package(&j.container) else {
        return None;
    };
    let formal = k.uninstantiated();
    p.info
        .packages
        .iter()
        .find(|(f, _)| *f == formal)
        .map(|(_, actual)| actual.clone())
}

/// Whether `k` declares a generic package.
fn generic_package(db: &dyn Db, k: &DeclKey) -> bool {
    matches!(
        ty::decl_kind(db, k),
        Some(DeclKind::InterfacePackage { .. })
    )
}

impl Ev<'_> {
    /// The package `c` denotes where the code being evaluated is: that of
    /// a generic package, of the environment, is its actual (LRM 6.5.5).
    pub(super) fn denoted(&self, c: &Container) -> Container {
        let Some(env) = self.env.as_ref().filter(|e| e.has_packages()) else {
            return c.clone();
        };
        fn walk(env: &Env, c: &Container) -> Container {
            // An instance bound with its parts is named by its own name.
            if matches!(env.package(c), Some(PackageActual::Elaborated(_))) {
                return c.clone();
            }
            let c = match c {
                Container::Decl(k) => match &k.instance {
                    Some(j) => {
                        let outer = walk(env, &j.container);
                        if outer == j.container {
                            c.clone()
                        } else {
                            Container::Decl(DeclKey {
                                instance: Some(Arc::new(Instance::new(outer, j.depth))),
                                ..k.clone()
                            })
                        }
                    }
                    None => c.clone(),
                },
                Container::Unit(_) => c.clone(),
            };
            match env.package(&c) {
                Some(PackageActual::Named(n)) => n.clone(),
                Some(_) => c,
                // A generic package of an instance bound here is the actual
                // it has there (LRM 6.5.5, 8.3).
                None => match formal_actual(env, &c) {
                    Some(actual) => walk(env, &actual),
                    None => c,
                },
            }
        }
        walk(env, c)
    }

    /// The instance `c`, declared in a package instance passed to this block,
    /// as the block that declares the outer one names it. Static evaluation
    /// knows its values by that name only. The name may denote another
    /// instance here, so it serves to read those values, and nothing else.
    /// None for one that is bound itself.
    pub(super) fn passed_as(&self, c: &Container) -> Option<Container> {
        let env = self.env.as_ref()?;
        let Container::Decl(k) = c else {
            return None;
        };
        let j = k.instance.as_ref()?;
        if env.package(c).is_some() || generic_package(self.db, k) {
            return None;
        }
        let outer = match env.package(&j.container) {
            Some(PackageActual::Elaborated(p)) => p.origin.clone().filter(|o| *o != j.container)?,
            _ => self.passed_as(&j.container)?,
        };
        let inst = Arc::new(Instance::new(outer, j.depth));
        Some(through(&k.uninstantiated(), &inst))
    }

    /// The package instance `site`, elaborated, when elaboration gives it
    /// values static evaluation does not: one bound in the environment, or
    /// a library instance that waits for a deferred constant.
    pub(super) fn elaborated_package(&self, site: &Container) -> Option<Arc<ElabPackage>> {
        let env = self.env.as_ref()?;
        if let Some(PackageActual::Elaborated(p)) = env.package(site) {
            return Some(p.clone());
        }
        if !library_level(self.db, site) {
            return None;
        }
        if let Container::Decl(k) = site
            && let Some(j) = &k.instance
        {
            let outer = self.elaborated_package(&j.container)?;
            return outer.part(&k.uninstantiated()).cloned();
        }
        if let Some(table) = env.instances() {
            return table.read(site);
        }
        if let Some(library) = &self.library {
            return library
                .instances
                .read_by_part(self.db, self.project, library, site);
        }
        match env.lib_values() {
            Some(lib) => lib.instances.packages.get(site).cloned(),
            None => super::library_instance_query(self.db, self.project, site.clone()),
        }
    }

    /// The package instance `site`, declared in a subprogram, elaborated in
    /// the environment of the block, when that gives it values static
    /// evaluation does not. Each call elaborates it (LRM 14.6); what depends
    /// on the call has no value here. The instances of one subprogram are
    /// elaborated together, in the order of the text. None while library
    /// packages are elaborated: an instance that no name reads could make a
    /// part wait for another.
    pub(super) fn elaborated_in_subprogram(
        &mut self,
        site: &Container,
    ) -> Option<Arc<ElabPackage>> {
        let env = self.env.as_ref()?;
        let Container::Decl(k) = site else {
            return None;
        };
        if self.library.is_some() || env.package(site).is_some() {
            return None;
        }
        // One declared in such an instance is elaborated with it.
        if let Some(j) = &k.instance {
            // Most are declared in no subprogram, which the outermost of the
            // instances around it tells.
            if !around(k).any(|k| matches!(k.arena, Arena::Body(_))) {
                return None;
            }
            let outer = self.elaborated_in_subprogram(&j.container)?;
            return outer.part(&k.uninstantiated()).cloned();
        }
        if !subprogram_site(site) {
            return None;
        }
        // An uninstantiated one is elaborated with the instances of the package
        // around it, not with the subprogram (LRM 14.4.2.9).
        if super::instances::in_nested_uninstantiated(self.db, self.project, k) {
            return None;
        }
        if !self.inst.called.contains_key(&k.arena) {
            let found = self.subprogram_instances(k.arena, env.clone());
            self.inst.called.insert(k.arena, found);
        }
        let called = self.inst.called.get(&k.arena)?;
        called
            .iter()
            .find(|(c, _)| c == site)
            .map(|(_, p)| p.clone())
    }

    fn subprogram_instances(
        &mut self,
        arena: Arena,
        env: Rc<Env>,
    ) -> Vec<(Container, Arc<ElabPackage>)> {
        let mut at = Ev::lazy(self.db, self.project, arena);
        let tree = at.root_cx.tree();
        let nested = InNested::of(self.db, self.project, arena);
        let sites: Vec<Container> = (0..tree.decls.len())
            .map(|i| DeclId(i as u32))
            .filter(|&d| {
                tree.decl(d).kind == DeclKind::PackageInstance && !nested.has(d.0 as usize)
            })
            .filter_map(|d| at.root_cx.table_key(d).map(Container::Decl))
            .collect();
        // Its constants and subtypes that need no parameter or variable.
        for (i, c) in at.conditional.iter_mut().enumerate() {
            if matches!(
                tree.decls[i].kind,
                DeclKind::Constant { .. } | DeclKind::Subtype | DeclKind::Type(_)
            ) {
                *c = None;
            }
        }
        let mut env = Env::inside(env);
        env.decls.extend(self.evaluated());
        // One that a call made here reaches again, before it is elaborated,
        // has its static values.
        for s in &sites {
            env.packages
                .insert(s.clone(), PackageActual::Named(s.clone()));
        }
        at.meter = self.meter.clone();
        at.replace_env(Some(Rc::new(env)));
        let mut out = Vec::new();
        let mut issues = Vec::new();
        for site in sites {
            if let Some((p, found)) = at.elaborate_package(&site) {
                issues.extend(found);
                at.bind_package(&site, &PackageActual::Elaborated(p.clone()));
                out.push((site, p));
            }
        }
        issues.append(&mut at.issues);
        // What needs the call is reported where the subprogram reads it.
        issues.retain(|i| {
            i.code != super::ops::code::NOT_ELABORATED
                || i.message.contains(super::instance::ENDLESS)
        });
        self.call_issues(arena, issues);
        out
    }

    /// Report the failures `found` in the arena of a subprogram at the call
    /// under way, with a note at the place.
    fn call_issues(&mut self, arena: Arena, found: Vec<super::Issue>) {
        let Some(call) = &self.run.site else { return };
        for i in found {
            let i = super::Issue {
                expr: call.expr,
                message: format!("{}, in the call of {}", i.message, call.callee),
                related: i.related.or(Some((arena, Loc::Expr(i.expr)))),
                ..i
            };
            if !self.issues.contains(&i) {
                self.issues.push(i);
            }
        }
    }

    /// The instance the package `c` is where it is declared.
    pub(crate) fn package_declared(&self, c: &Container) -> Option<Container> {
        let c = self.denoted(c);
        match self.env.as_ref().and_then(|e| e.package(&c)) {
            Some(p @ PackageActual::Elaborated(_)) => p.container(),
            _ => self.passed_as(&c).or(Some(c)),
        }
    }

    /// The package the name `c` of a package denotes, as a generic package
    /// of another block has it for its actual (LRM 14.3.3.5).
    fn package_actual(&mut self, c: &Container) -> PackageActual {
        let c = self.denoted(c);
        match self.env.as_ref().and_then(|e| e.package(&c)).cloned() {
            Some(PackageActual::Elaborated(p)) => PackageActual::of(self.carry(&p, None)),
            _ => match self.static_package(&c) {
                Some(p) => PackageActual::of(self.carry(&p, None)),
                None => PackageActual::Named(c),
            },
        }
    }

    /// The instance `c` of [`Self::passed_as`] with its static values, to be
    /// passed on: neither name of it means the same in another block.
    fn static_package(&self, c: &Container) -> Option<Arc<ElabPackage>> {
        let (db, project) = (self.db, self.project);
        let origin = self.passed_as(c)?;
        let mut info = (*instance_info(db, project, c.clone())).clone();
        let shape = info.shape.clone()?;
        info.values = instance_info(db, project, origin.clone()).values.clone();
        let values = |arena| instance_values(db, project, origin.clone(), arena);
        let (spec, body) = (values(shape.spec), shape.body.map(values));
        let mut out = ElabPackage::of(Arc::new(info), spec, body, Vec::new(), false);
        // Declared in one passed by name, it is known by its name there too.
        if let Some(h) = self.named_home(c) {
            out.named = true;
            out.set_home(Some(AtHome {
                name: origin.clone(),
                ..h
            }));
        }
        out.origin = Some(origin);
        Some(Arc::new(out))
    }

    /// The home of the [`PackageActual::Block`] that `c` is declared in.
    fn named_home(&self, c: &Container) -> Option<AtHome> {
        let Container::Decl(k) = c else { return None };
        let outer = &k.instance.as_ref()?.container;
        match self.env.as_ref()?.package(outer) {
            Some(PackageActual::Elaborated(p)) if p.named => p.home.clone(),
            Some(_) => None,
            None => self.named_home(outer),
        }
    }

    /// [`Self::package_actual`] of `c` as another design entity or block has
    /// it. None where `c` depends on a generic package of this block whose
    /// actual is not known, as in the root: the name of `c` would denote
    /// another package there, also the one being passed, which would then be
    /// a part of itself without end.
    pub(crate) fn passed_package(&mut self, c: &Container) -> Option<PackageActual> {
        // Each generic package on the way is followed here: static evaluation
        // knows some, and the name of one means another package there.
        let c = self.followed(c, &mut FastMap::default());
        match self.package_actual(&c) {
            PackageActual::Named(c) if self.open_package(&c) => None,
            PackageActual::Named(c) => Some(match self.block_package(&c) {
                Some(p) => PackageActual::of(p),
                None => PackageActual::Named(c),
            }),
            p => Some(p),
        }
    }

    /// The instance `c` of this block, whose values static evaluation gives,
    /// as it is passed out when a call of its subprograms needs the block.
    fn block_package(&mut self, c: &Container) -> Option<Arc<ElabPackage>> {
        let (db, project) = (self.db, self.project);
        if library_level(db, c) {
            return None;
        }
        let info = instance_info(db, project, c.clone());
        let shape = info.shape.clone()?;
        let needs = reads_block(db, project, &info, None)
            || info.packages.iter().any(|(_, a)| {
                !matches!(self.passed_package(a), None | Some(PackageActual::Named(_)))
            });
        if !needs {
            return None;
        }
        let values = |arena| instance_values(db, project, c.clone(), arena);
        let (spec, body) = (values(shape.spec), shape.body.map(values));
        let mut p = ElabPackage::of(info, spec, body, Vec::new(), false);
        p.named = true;
        Some(self.carry(&Arc::new(p), None))
    }

    /// Whether the package `c`, as [`Self::denoted`] gives it, depends on a
    /// generic package of a block that has no known actual. An instance
    /// declared in a block, one of whose generic packages denotes such a
    /// package, is bound with its parts ([`Self::package_waits`]), so one that
    /// is not bound does not depend on it.
    fn open_package(&self, c: &Container) -> bool {
        let (db, project) = (self.db, self.project);
        let mut todo = vec![c.clone()];
        let mut met = crate::base::FastSet::default();
        let mut known = FastMap::default();
        while let Some(c) = todo.pop() {
            let c = self.followed(&c, &mut known);
            let Container::Decl(k) = &c else { continue };
            if self.closed_package(&c) || !met.insert(c.clone()) {
                continue;
            }
            if generic_package(db, k) {
                return true;
            }
            // An instance declared in another has the values static
            // evaluation gives it wherever it is named.
            if let Some(j) = &k.instance {
                if super::held::instance_left(db, project, &c).values {
                    todo.push(j.container.clone());
                }
                let info = instance_info(db, project, c.clone());
                todo.extend(info.packages.iter().map(|(_, a)| a.clone()));
            }
        }
        false
    }

    /// Whether the package `c` means the same in every block, or is bound
    /// with its parts.
    fn closed_package(&self, c: &Container) -> bool {
        let bound = self.env.as_ref().and_then(|e| e.package(c));
        library_level(self.db, c) || matches!(bound, Some(PackageActual::Elaborated(_)))
    }

    /// The package `c` denotes, each generic package on the way to it, of an
    /// instance or of the environment, being its actual (LRM 6.5.5, 8.3):
    /// `h.r.q` is the actual `q` has in the actual `r` has in `h`. One without
    /// a known actual stays as it is. `known` holds what was found before.
    fn followed(&self, c: &Container, known: &mut FastMap<Container, Container>) -> Container {
        let mut c = self.denoted(c);
        let mut met = Vec::new();
        while !self.closed_package(&c) {
            if let Some(found) = known.get(&c) {
                c = found.clone();
                break;
            }
            // Until it is found, so that one that leads back to itself ends.
            known.insert(c.clone(), c.clone());
            met.push(c.clone());
            let Container::Decl(k) = &c else { break };
            let Some(j) = &k.instance else { break };
            let outer = self.followed(&j.container, known);
            let next = if generic_package(self.db, k) {
                let formal = k.uninstantiated();
                let info = instance_info(self.db, self.project, outer.clone());
                let actual = info.packages.iter().find(|(f, _)| *f == formal);
                actual.map(|(_, a)| self.denoted(a))
            } else {
                None
            };
            match next {
                Some(actual) => c = actual,
                None => {
                    c = Container::Decl(DeclKey {
                        instance: Some(Arc::new(Instance::new(outer, j.depth))),
                        ..k.clone()
                    });
                    break;
                }
            }
        }
        for m in met {
            known.insert(m, c.clone());
        }
        c
    }

    /// `p` as it is passed out of this block, with the packages it uses;
    /// `outer` is the instance it is passed with, if any.
    fn carry(&mut self, p: &Arc<ElabPackage>, outer: Option<&Container>) -> Arc<ElabPackage> {
        let (db, project) = (self.db, self.project);
        let mut info = (*p.info).clone();
        let site = info.shape.as_ref().map(|s| s.inst.container.clone());
        let mut parts: Vec<_> = p
            .parts
            .iter()
            .map(|(k, e)| (k.clone(), self.carry(e, site.as_ref())))
            .collect();
        let mut unknown = Vec::new();
        for (f, c) in &mut info.packages {
            if parts.iter().any(|(k, _)| k == f) {
                continue;
            }
            match self.passed_package(c) {
                Some(PackageActual::Named(n)) => *c = n,
                Some(PackageActual::Elaborated(e) | PackageActual::Block(_, e)) => {
                    parts.push((f.clone(), e));
                }
                None => unknown.push(f.clone()),
            }
        }
        info.packages.retain(|(f, _)| !unknown.contains(f));
        let opaque = closed_code(db, project, &info, outer);
        // One passed on has the home it was passed to this block with.
        let home = match (&p.home, &site) {
            (Some(h), _) => Some(h.clone()),
            (None, Some(site)) if reads_block(db, project, &info, outer) => self.home_of(site),
            _ => None,
        };
        let mut out = ElabPackage::of(
            Arc::new(info),
            p.spec.clone(),
            p.body.clone(),
            parts,
            opaque,
        );
        out.carried = true;
        out.named = p.named;
        out.origin = p.origin.clone();
        out.set_home(home);
        Arc::new(out)
    }

    /// Whether elaboration gives the instance `site`, as the code being
    /// evaluated sees it, or an instance declared in it, values static
    /// evaluation does not, or whether a generic package of the block without
    /// a known actual belongs to it.
    fn package_waits(&self, info: &InstanceInfo, site: &Container) -> bool {
        let env = self.env.as_ref();
        if info.packages.iter().any(|(_, c)| {
            let d = self.denoted(c);
            d != *c
                || env.is_some_and(|e| e.package(&d).is_some())
                || self.passed_as(&d).is_some()
                || self.open_package(&d)
        }) {
            return info.shape.is_some();
        }
        super::held::instance_left(self.db, self.project, site).values
    }
}

impl<'a> Ev<'a> {
    /// The package instance declared as `site` in the arena being
    /// evaluated, elaborated here (LRM 14.4.2.9), with the failures found,
    /// at the instantiation. None when static evaluation gave it every
    /// value it has. The instances declared in it are elaborated with it, on
    /// a stack of their own.
    pub(crate) fn elaborate_package(
        &mut self,
        site: &Container,
    ) -> Option<(Arc<ElabPackage>, Vec<super::Issue>)> {
        let mut stack = vec![self.start_package(site)?];
        while let Some(top) = stack.last_mut() {
            if let Some((k, site, at)) = top.part.next_instance() {
                if let Some(inner) = top.part.ev.start_package(&site) {
                    top.part.waits = Some((k, at));
                    stack.push(inner);
                }
                continue;
            }
            // Then its body (LRM 14.4.2.9), whose declarations read those of
            // its declaration.
            if top.start_body() {
                continue;
            }
            let done = stack.pop()?.finish();
            match stack.last_mut() {
                Some(around) => around.part.bind(done),
                None => return Some(done),
            }
        }
        None
    }

    /// Start to elaborate the package instance declared as `site`: its
    /// generics have their values. None when static evaluation gave it every
    /// value it has.
    fn start_package(&mut self, site: &Container) -> Option<Elaborating<'a>> {
        // What a used up budget leaves out is given up with the rest.
        if self.spent() {
            return None;
        }
        let (db, project) = (self.db, self.project);
        let seen = self.seen(site);
        let mut info = instance_info(db, project, seen.clone());
        if info.recursive {
            info = Arc::new(unknown_info(db, project, &seen)?);
        }
        let shape = info.shape.clone()?;
        if !self.package_waits(&info, &seen) {
            return None;
        }
        let (arena, name, map) = generic_map(db, site)?;
        if arena != self.arena() || unknown_formal(|f| self.cx.formal_of(f), &map) {
            return None;
        }
        db.note_steps("elab package instance", 1);
        self.bind_own();
        let mut info = (*info).clone();
        for (_, c) in &mut info.packages {
            *c = self.denoted(c);
        }
        // The generics in turn (LRM 14.3.2, 14.3.3): those static
        // evaluation gave a value keep it.
        let types = ty::instance_types(db, project, seen.clone());
        let cx = Rc::new(Cx::new(db, project, shape.spec));
        let n = cx.tree().decls.len();
        let mut ev = Ev::with_cx(db, project, cx, Own::Lazy(vec![Slot::Todo; n]));
        ev.global_subtypes = vec![false; n];
        ev.elaborate_inside(&shape);
        ev.meter = self.meter.clone();
        ev.spend(1);
        ev.replace_env(self.env.clone());
        let parent = ev.parent_scope(&info);
        let root = ev
            .inst
            .register(seen.clone(), Arc::new(info.clone()), parent, None);
        ev.inst.root = root;
        ev.inst.cur = root;
        ev.give_enclosing();
        ev.elaborate_around();
        for (d, v) in &info.values {
            if !matches!(open_stop(v), Some(w) if w != Why::Limit) {
                ev.set_own(*d, v.clone());
            }
        }
        let mut issues = Vec::new();
        for (i, f) in types.formals.iter().enumerate() {
            let Some(d) = ev.root_cx.table_find(&f.key) else {
                continue;
            };
            let Some(slot) = info.values.iter_mut().find(|(x, _)| *x == d) else {
                continue;
            };
            if !matches!(open_stop(&slot.1), Some(w) if w != Why::Limit) {
                continue;
            }
            let actual = {
                let cx = &self.cx;
                match association(|f| cx.formal_of(f), &map, i, &f.key) {
                    Associated::Whole(HirActual::Expr(x)) => Some(*x),
                    // The actuals of its elements are not put together.
                    Associated::Parts => continue,
                    _ => None,
                }
            };
            let v = match (&f.kind, actual) {
                (DeclKind::InterfaceType, Some(x)) => DeclVal::Subtype(self.indication(x)),
                (DeclKind::InterfaceType, None) => continue,
                _ => {
                    let Some(DeclData::Object { subtype, init }) = ev.decl_data(d) else {
                        continue;
                    };
                    super::direct::kept(DeclVal::Constant(
                        self.generic_value(&mut ev, subtype, init, actual),
                    ))
                }
            };
            // A read without a name of its own is reported at the actual.
            self.early_read(actual.unwrap_or(name));
            ev.set_own(d, v.clone());
            slot.1 = v;
        }
        // A default that fails is reported at the instantiation, with a
        // note at the default.
        relate(
            &mut issues,
            std::mem::take(&mut ev.issues),
            shape.spec,
            name,
        );
        let info = Arc::new(info);
        let env = self.env.clone().unwrap_or_default();
        let part = Part::new(
            db,
            project,
            &seen,
            shape.spec,
            &shape,
            &info,
            &env,
            None,
            self.meter.clone(),
        );
        Some(Elaborating {
            seen,
            name,
            shape,
            info,
            env,
            issues,
            parts: Vec::new(),
            spec: None,
            part: Box::new(part),
        })
    }

    /// The value of a generic constant of the instance `ev` evaluates, with
    /// the subtype indication and default given: that of `actual`,
    /// evaluated here, or the default (LRM 6.5.6.2, 14.3.3.1).
    fn generic_value(
        &mut self,
        ev: &mut Ev<'_>,
        subtype: ExprId,
        default: Option<ExprId>,
        actual: Option<ExprId>,
    ) -> Result<Const, Stop> {
        let sub = ev.indication(subtype)?;
        // A formal whose subtype leaves an index range open takes it from
        // its value (LRM 5.3.2.2 c), as `convert_to` gives it.
        let (value, sub) = match actual {
            Some(x) => {
                let v = self.expr_in(x, Some(&sub))?;
                self.convert_to(x, v, &sub)?
            }
            None => {
                let x = default.ok_or(Stop::NotStatic(Why::Typing))?;
                let v = ev.expr_in(x, Some(&sub))?;
                ev.convert_to(x, v, &sub)?
            }
        };
        debug_assert!(closed(&sub), "a generic constant keeps an open subtype");
        Ok(Const {
            value,
            sub,
            global: true,
        })
    }
}

/// Why static evaluation gave a generic no value, if it did not fail.
fn open_stop(v: &DeclVal) -> Option<Why> {
    match v {
        DeclVal::Constant(Err(Stop::NotStatic(w))) | DeclVal::Subtype(Err(Stop::NotStatic(w))) => {
            Some(*w)
        }
        _ => None,
    }
}

/// Add the failures `found` in `arena` of an instance to `issues`, at the
/// name `at` of its uninstantiated package.
fn relate(issues: &mut Vec<super::Issue>, found: Vec<super::Issue>, arena: Arena, at: ExprId) {
    issues.extend(found.into_iter().map(|i| super::Issue {
        related: i.related.or(Some((arena, Loc::Expr(i.expr)))),
        expr: at,
        ..i
    }));
}

/// A package instance being elaborated.
struct Elaborating<'a> {
    /// The instance, as the code around it sees it.
    seen: Container,
    /// The name of its uninstantiated package, where failures are reported.
    name: ExprId,
    shape: Shape,
    info: Arc<InstanceInfo>,
    env: Rc<Env>,
    issues: Vec<super::Issue>,
    /// The instances declared in it, those of the part under way left out.
    parts: Vec<(DeclKey, Arc<ElabPackage>)>,
    /// The values of its declaration, once its body is under way.
    spec: Option<Arc<ArenaValues>>,
    part: Box<Part<'a>>,
}

impl Elaborating<'_> {
    /// Take the values of the part under way, which is complete.
    fn take_part(&mut self) -> Arc<ArenaValues> {
        let (values, parts, found) = self.part.finish();
        relate(&mut self.issues, found, self.part.arena, self.name);
        self.parts.extend(parts);
        Arc::new(values)
    }

    /// After its declaration, start with its body, if it has one.
    fn start_body(&mut self) -> bool {
        let (None, Some(body)) = (&self.spec, self.shape.body) else {
            return false;
        };
        let spec = self.take_part();
        let half = ElabPackage::new(
            self.info.clone(),
            spec.clone(),
            None,
            self.parts.clone(),
            false,
        );
        self.spec = Some(spec);
        let (db, project) = (self.part.ev.db, self.part.ev.project);
        *self.part = Part::new(
            db,
            project,
            &self.seen,
            body,
            &self.shape,
            &self.info,
            &self.env,
            Some(half),
            self.part.ev.meter.clone(),
        );
        true
    }

    /// The package, once its last part is complete, with the failures found.
    fn finish(mut self) -> (Arc<ElabPackage>, Vec<super::Issue>) {
        let last = self.take_part();
        let (spec, body) = match self.spec {
            Some(spec) => (spec, Some(last)),
            None => (last, None),
        };
        let package = ElabPackage::new(self.info, spec, body, self.parts, false);
        (package, self.issues)
    }
}

/// The declarations of the declaration or the body of a package instance
/// being elaborated, in their order.
struct Part<'a> {
    ev: Ev<'a>,
    arena: Arena,
    seen: Container,
    info: Arc<InstanceInfo>,
    /// For the body, the elaborated declaration.
    half: Option<Arc<ElabPackage>>,
    /// Per declaration, its key when it belongs to the package.
    keys: Vec<Option<DeclKey>>,
    nested: InNested,
    /// Per declaration, whether it is evaluated here.
    todo: Vec<bool>,
    /// Whether it holds more instances than are elaborated with it.
    many: bool,
    /// The next declaration.
    next: usize,
    /// The instances declared in it, elaborated.
    parts: Vec<(DeclKey, Arc<ElabPackage>)>,
    /// The instance declared in it that is being elaborated, and its name as
    /// this instance sees it.
    waits: Option<(DeclKey, Container)>,
}

impl<'a> Part<'a> {
    /// The part `arena` of the package instance `seen` in the environment
    /// `env`, with the generics `info` gives; for the body, `half` is the
    /// elaborated declaration.
    #[allow(clippy::too_many_arguments)]
    fn new(
        db: &'a dyn Db,
        project: Project,
        seen: &Container,
        arena: Arena,
        shape: &Shape,
        info: &Arc<InstanceInfo>,
        env: &Rc<Env>,
        half: Option<Arc<ElabPackage>>,
        meter: Option<Rc<Meter>>,
    ) -> Self {
        let statics = instance_values(db, project, seen.clone(), arena);
        let cx = Rc::new(Cx::new(db, project, arena));
        let n = cx.tree().decls.len();
        let keys: Vec<Option<DeclKey>> = (0..n)
            .map(|i| cx.table_key(DeclId(i as u32)).filter(|k| shape.inside(k)))
            .collect();
        let nested = InNested::new(db, project, arena, shape);
        let mut todo = vec![false; n];
        let slots = (0..n)
            .map(|i| {
                if arena == shape.spec
                    && let Some((_, v)) = info.values.iter().find(|(x, _)| x.0 as usize == i)
                {
                    return Slot::Done(v.clone());
                }
                let v = (statics.decls.get(i).cloned()).unwrap_or(DeclVal::Deferred(Why::Parts));
                let inside = keys[i].is_some();
                // What lies outside the package is evaluated when it is read.
                // So is a declaration of a generic package declared in it.
                let apart = !inside || nested.has(i);
                if waits(&v) || apart && matches!(v, DeclVal::None) {
                    todo[i] = !apart;
                    Slot::Todo
                } else {
                    Slot::Done(v)
                }
            })
            .collect();
        let mut ev = Ev::with_cx(db, project, cx, Own::Lazy(slots));
        ev.global_subtypes = statics.global_subtypes.clone();
        ev.global_subtypes.resize(n, false);
        ev.inst.outside = keys.iter().map(Option::is_none).collect();
        ev.elaborate_inside(shape);
        ev.meter = meter;
        ev.spend(n as u64);
        ev.replace_env(Some(Rc::new(Env::inside(env.clone()))));
        if let Some(h) = &half {
            for (k, p) in &h.parts {
                let at = through(k, &shape.inst);
                ev.bind_package(&at, &PackageActual::Elaborated(p.clone()));
            }
        }
        let parent = ev.parent_scope(info);
        let root = ev
            .inst
            .register(seen.clone(), info.clone(), parent, half.clone());
        ev.inst.root = root;
        ev.inst.cur = root;
        ev.give_enclosing();
        ev.elaborate_around();
        Self {
            ev,
            arena,
            seen: seen.clone(),
            info: info.clone(),
            half,
            keys,
            nested,
            todo,
            many: super::held::instance_left(db, project, seen).many,
            next: 0,
            parts: Vec::new(),
            waits: None,
        }
    }

    /// Evaluate its declarations up to the next package instance that waits
    /// for elaboration: that one, by its key, its name where it is declared
    /// and its name as this instance sees it.
    fn next_instance(&mut self) -> Option<(DeclKey, Container, Container)> {
        let n = self.keys.len();
        while self.next < n {
            let i = self.next;
            self.next += 1;
            let Some(k) = &self.keys[i] else { continue };
            if self.nested.has(i) {
                continue;
            }
            let d = DeclId(i as u32);
            if self.ev.root_cx.tree().decl(d).kind != DeclKind::PackageInstance {
                if self.todo[i] {
                    let _ = self.ev.own_decl(d);
                }
                continue;
            }
            if self.many {
                continue;
            }
            // Elaborated with it, where it is declared (LRM 14.4.2.9): its
            // code sees the declarations of this instance before it.
            let ev = &mut self.ev;
            let site = Container::Decl(k.clone());
            let at = ev.seen(&site);
            if !ev.package_waits(&instance_info(ev.db, ev.project, at.clone()), &at) {
                continue;
            }
            let so_far = Arc::new(ArenaValues {
                decls: ev.own_values(n),
                global_subtypes: ev.global_subtypes.clone(),
                ..ArenaValues::default()
            });
            let info = self.info.clone();
            let partial = match &self.half {
                Some(h) => ElabPackage::new(info, h.spec.clone(), Some(so_far), Vec::new(), false),
                None => ElabPackage::new(info, so_far, None, Vec::new(), false),
            };
            ev.bind_package(&self.seen, &PackageActual::Elaborated(partial));
            return Some((k.clone(), site, at));
        }
        None
    }

    /// Bind the instance it waits for, elaborated, with the failures found.
    fn bind(&mut self, (p, issues): (Arc<ElabPackage>, Vec<super::Issue>)) {
        let Some((k, at)) = self.waits.take() else {
            return;
        };
        self.ev.issues.extend(issues);
        self.ev
            .bind_package(&at, &PackageActual::Elaborated(p.clone()));
        self.parts.push((k, p));
    }

    /// Its values, the instances declared in it and the failures found.
    #[allow(clippy::type_complexity)]
    fn finish(
        &mut self,
    ) -> (
        ArenaValues,
        Vec<(DeclKey, Arc<ElabPackage>)>,
        Vec<super::Issue>,
    ) {
        let values = ArenaValues {
            decls: self.ev.own_values(self.keys.len()),
            global_subtypes: std::mem::take(&mut self.ev.global_subtypes),
            ..ArenaValues::default()
        };
        (
            values,
            std::mem::take(&mut self.parts),
            std::mem::take(&mut self.ev.issues),
        )
    }
}

impl<'a> Ev<'a> {
    /// An evaluator of the interface of a component declared in the
    /// package instance `site`, in `arena` of the uninstantiated package,
    /// whose generics and ports are `formals`: they are evaluated with the
    /// values of that instance (LRM 4.9), as the environment `env` has it.
    /// None when evaluation does not follow the instance.
    pub(crate) fn in_instance(
        db: &'a dyn Db,
        project: Project,
        site: &Container,
        arena: Arena,
        formals: &[DeclId],
        env: Rc<Env>,
        contexts: &mut super::env::Contexts,
    ) -> Option<Self> {
        let cx = contexts.get(db, project, arena);
        let n = cx.tree().decls.len();
        let mut ev = Self::with_cx(db, project, cx, Own::Lazy(vec![Slot::Shared; n]));
        ev.meter = contexts.meter.clone();
        ev.replace_env(Some(env));
        let s = ev.scope_id(site)?;
        let scope = ev.inst.get(s)?;
        let values = match scope.elab.as_ref().and_then(|p| p.values(arena)) {
            Some(v) => v.clone(),
            None => instance_values(db, project, scope.site.clone(), arena),
        };
        ev.global_subtypes = values.global_subtypes.clone();
        ev.global_subtypes.resize(n, false);
        ev.shared = Some(values);
        ev.inst.root = s;
        ev.inst.cur = s;
        ev.forget(formals);
        Some(ev)
    }
}

impl Ev<'_> {
    /// Evaluate the declarations of the uninstantiated package of `shape`
    /// also where they are in a generate statement or a subprogram: the
    /// instance evaluated is elaborated in the block or call that declares
    /// it (LRM 14.4.2.9).
    pub(super) fn elaborate_inside(&mut self, shape: &Shape) {
        if self.conditional.iter().all(Option::is_none) {
            return;
        }
        for i in 0..self.conditional.len() {
            if self
                .root_cx
                .table_key(DeclId(i as u32))
                .is_some_and(|k| shape.inside(&k))
            {
                self.conditional[i] = None;
            }
        }
    }

    /// [`Self::elaborate_inside`] for the instances around the root one: the
    /// block or call that elaborates it elaborates those too (LRM 14.4.2.9).
    fn elaborate_around(&mut self) {
        let mut at = self.inst.root;
        while let Some(s) = self.inst.get(at)
            && s.parent < at
        {
            at = s.parent;
            if let Some(s) = self.inst.get(at)
                && let Some(shape) = s.shape()
            {
                self.elaborate_inside(shape);
            }
        }
    }

    /// The package declared as `site` in the arena being evaluated, as the
    /// current instance sees it.
    fn seen(&self, site: &Container) -> Container {
        self.map_container(site)
    }

    /// Bind the package `site`, and what belongs to it, in the environment.
    pub(crate) fn bind_package(&mut self, site: &Container, actual: &PackageActual) {
        let mut env = self.env.take().unwrap_or_default();
        if Rc::strong_count(&env) > 1 {
            self.db.note_steps("elab environment copy", env.decls.len());
        }
        Rc::make_mut(&mut env).bind_package(site.clone(), actual);
        self.replace_env(Some(env));
    }

    /// Bind the declarations of the block evaluated so far in the
    /// environment, where the subprograms of the block that a package
    /// instance calls read them (LRM 6.5.6.2, 14.3.3.4). Those of an
    /// instance are read through it, those of a library part in the values
    /// of the library.
    fn bind_own(&mut self) {
        if self.inst.root != 0 || self.library.is_some() || self.journal.is_empty() {
            return;
        }
        let evaluated = self.evaluated();
        self.journal.clear();
        let mut env = self.env.take().unwrap_or_default();
        Rc::make_mut(&mut env).decls.extend(evaluated);
        self.replace_env(Some(env));
    }

    /// The declarations of the block evaluated since they were last bound
    /// in the environment, with their values.
    fn evaluated(&self) -> Vec<(DeclKey, DeclVal)> {
        let Own::Lazy(slots) = &self.own else {
            return Vec::new();
        };
        if self.inst.root != 0 {
            return Vec::new();
        }
        self.journal
            .iter()
            .filter_map(
                |&i| match (slots.get(i as usize), self.root_cx.table_key(DeclId(i))) {
                    (Some(Slot::Done(v)), Some(k))
                        if !super::left_to_elaboration(v)
                            && !matches!(v, DeclVal::None | DeclVal::Deferred(_)) =>
                    {
                        Some((k.clone(), v.clone()))
                    }
                    _ => None,
                },
            )
            .collect()
    }

    /// The values of the evaluator's own declarations evaluated so far.
    fn own_values(&self, n: usize) -> Vec<DeclVal> {
        match &self.own {
            Own::Lazy(slots) => (0..n)
                .map(|i| match slots.get(i) {
                    Some(Slot::Done(v)) => v.clone(),
                    _ => DeclVal::None,
                })
                .collect(),
            Own::Done(v) => v.decls.clone(),
        }
    }
}
