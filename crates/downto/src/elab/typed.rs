//! What the design stage reads of an elaborated block, beside what the
//! dumps show: the values its declarative parts gave its declarations, what
//! its generic types and subprograms denote as typing names it, and the
//! component of each component instance. Elaboration keeps what it computes
//! here; nothing is evaluated for it.
//!
//! [`Replay`] makes the environment of a block from this again, to evaluate
//! in it what elaboration has no need of, such as the default of a
//! connected port.
use super::block::{Generic, Header};
use super::local::{Bodies, Shared};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::{Contexts, DeclVal, Env, Ev, PackageActual, Stop, Sub, Value};
use crate::hir::{BodyId, DeclKind, ExprId, RegionId};
use crate::index::UnitSource;
use crate::ir::FastMap;
use crate::resolve::{Arena, Container, DeclKey, Instance};
use crate::ty::{self, AliasTy, DeclTy, Overload, Subtype, Ty, Uninstantiated};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;

/// A declarative region elaborated for one block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Typed {
    pub unit: UnitSource,
    pub region: RegionId,
    /// The header of a block statement.
    pub generics: Vec<(DeclKey, Generic)>,
    pub ports: Vec<(DeclKey, Result<Sub, Stop>)>,
    /// What the generic types of the header denote.
    pub types: Option<Arc<TypeScope>>,
    /// The values elaboration gave declarations: a generate parameter, then
    /// those static evaluation left to it.
    pub decls: Vec<(DeclKey, DeclVal)>,
    /// The subtypes object aliases view their signals with.
    pub aliases: Vec<(DeclKey, Sub)>,
    pub packages: Vec<(Container, PackageActual)>,
    /// The initial values of signals elaboration evaluated.
    pub inits: Vec<(DeclKey, Result<Value, Stop>)>,
}

impl Typed {
    pub fn new(unit: UnitSource, region: RegionId) -> Self {
        Self {
            unit,
            region,
            generics: Vec::new(),
            ports: Vec::new(),
            types: None,
            decls: Vec::new(),
            aliases: Vec::new(),
            packages: Vec::new(),
            inits: Vec::new(),
        }
    }
}

/// What the generic types of a header denote (LRM 6.5.3), and the generic
/// subprograms of its generic packages.
#[derive(Debug)]
pub struct TypeScope {
    /// Of the rest, so that the headers of a deep hierarchy are hashed at
    /// the cost of their own generics.
    hash: u64,
    actuals: Vec<(DeclKey, TypeActual)>,
    subprograms: Vec<(DeclKey, SubActual)>,
    /// For a block statement, the scope around it, whose generic types are
    /// visible in the block.
    around: Option<Arc<TypeScope>>,
}

/// The subtype a generic type denotes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeActual {
    pub subtype: Subtype,
    /// What the generic types `subtype` is made of denote: those visible
    /// where the actual is. None where it is made of none.
    pub scope: Option<Arc<TypeScope>>,
}

impl PartialEq for TypeScope {
    fn eq(&self, o: &Self) -> bool {
        if self.hash != o.hash
            || self.actuals.len() != o.actuals.len()
            || self.subprograms != o.subprograms
            || self.around != o.around
        {
            return false;
        }
        // The actuals of one map share their scope, which is compared once.
        let mut last = None;
        self.actuals.iter().zip(&o.actuals).all(|((k, a), (l, b))| {
            let same = match (&a.scope, &b.scope) {
                (Some(x), Some(y)) => {
                    let pair = (Arc::as_ptr(x), Arc::as_ptr(y));
                    last == Some(pair) || {
                        last = Some(pair);
                        x == y
                    }
                }
                (None, None) => true,
                _ => false,
            };
            same && k == l && a.subtype == b.subtype
        })
    }
}

impl Eq for TypeScope {}

impl Hash for TypeScope {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

impl TypeScope {
    /// The scope of a header with `names` within `around`: that itself when
    /// the header has no such generics.
    pub(super) fn new(names: Names, around: Option<&Arc<TypeScope>>) -> Option<Arc<Self>> {
        let Names { types, subprograms } = names;
        if types.is_empty() && subprograms.is_empty() {
            return around.cloned();
        }
        let mut h = std::hash::DefaultHasher::new();
        (&types, &subprograms, around).hash(&mut h);
        Some(Arc::new(Self {
            hash: h.finish(),
            actuals: types,
            subprograms,
            around: around.cloned(),
        }))
    }

    /// What the generic type `k` denotes.
    pub fn get(&self, k: &DeclKey) -> Option<&TypeActual> {
        let mut scope = self;
        loop {
            if let Some((_, a)) = scope.actuals.iter().find(|(x, _)| x == k) {
                return Some(a);
            }
            scope = scope.around.as_deref()?;
        }
    }

    /// What the generic types of its own header denote.
    pub fn types(&self) -> impl Iterator<Item = &TypeActual> {
        self.actuals.iter().map(|(_, a)| a)
    }

    /// What the generic subprograms of the generic packages of its own
    /// header denote.
    pub fn subprograms(&self) -> impl Iterator<Item = &SubActual> {
        self.subprograms.iter().map(|(_, s)| s)
    }

    /// What the generic subprogram `k` of a generic package denotes.
    pub fn subprogram(&self, k: &DeclKey) -> Option<&SubActual> {
        let mut scope = self;
        loop {
            if let Some((_, a)) = scope.subprograms.iter().find(|(x, _)| x == k) {
                return Some(a);
            }
            scope = scope.around.as_deref()?;
        }
    }
}

/// What generics that have no value denote, by generic.
#[derive(Debug, Clone, Default)]
pub(super) struct Names {
    pub(super) types: Vec<(DeclKey, TypeActual)>,
    /// Those of generic packages alone: the header lists its own.
    pub(super) subprograms: Vec<(DeclKey, SubActual)>,
}

impl Names {
    pub(super) fn extend(&mut self, more: Self) {
        self.types.extend(more.types);
        self.subprograms.extend(more.subprograms);
    }
}

/// The subtype `s`, written where `scope` is visible, as the actual of a
/// generic type.
pub(super) fn type_actual(db: &dyn Db, s: Subtype, scope: Option<&Arc<TypeScope>>) -> TypeActual {
    let Some(scope) = scope else {
        return TypeActual {
            subtype: s,
            scope: None,
        };
    };
    // A generic type handed on is what it denotes, so that a chain of
    // headers does not grow.
    if let Ty::Decl(k) = &s.base
        && s.mark.as_ref().is_none_or(|m| m == k)
        && s.constraint.is_none()
        && s.resolution.is_none()
        && let Some(a) = scope.get(k)
    {
        return a.clone();
    }
    // A type of a library is made of no generic type of a design entity.
    let within = matches!(&s.base, Ty::Decl(k) if !crate::eval::library_key(db, k));
    TypeActual {
        subtype: s,
        scope: within.then(|| scope.clone()),
    }
}

/// What the generic types and subprograms of the package that the generic
/// package `formal` denotes are, as they are seen through `formal`, those of
/// the generic packages of that package included. The actual is the package
/// `site`, named where `scope` and the generic subprograms `subs` are
/// visible (LRM 6.5.5, 14.3.3.5).
pub(super) fn package_names(
    db: &dyn Db,
    project: Project,
    formal: &DeclKey,
    site: &Container,
    scope: Option<&Arc<TypeScope>>,
    subs: &FastMap<DeclKey, SubActual>,
    ev: &Ev<'_>,
) -> Names {
    let through = |c: &Container, types: &ty::InstanceTypes| {
        let shape = ty::shape(db, project, c, types.of.as_ref()?)?;
        Some(Arc::new(Instance::new(c.clone(), shape.inst.depth)))
    };
    let mut out = Names::default();
    // Nesting ends with that of the declarations.
    let mut todo = vec![(Container::Decl(formal.clone()), site.clone())];
    while let Some((formal, site)) = todo.pop() {
        // What is elaborated is given up once the limit on work is passed.
        ev.spend(1);
        if ev.spent() {
            break;
        }
        let types = ty::instance_types(db, project, formal.clone());
        let given = ty::instance_types(db, project, site.clone());
        let (Some(inst), Some(from)) = (through(&formal, &types), through(&site, &given)) else {
            continue;
        };
        for f in &types.formals {
            let seen = |instance: &Arc<Instance>| DeclKey {
                instance: Some(instance.clone()),
                ..f.key.clone()
            };
            match (&f.kind, given.actual(&f.key)) {
                (DeclKind::InterfaceType, Some(ty::Actual::Type(t))) => {
                    let a = type_actual(db, (**t).clone(), scope);
                    out.types.push((seen(&inst), a));
                }
                // The site is a generic package itself.
                (DeclKind::InterfaceType, _) => {
                    let a = scope.and_then(|s| s.get(&seen(&from)));
                    out.types.extend(a.map(|a| (seen(&inst), a.clone())));
                }
                (DeclKind::InterfaceSubprogram { .. }, _) => {
                    let o = Overload::Decl(seen(&from));
                    let s = denoted(db, project, &o, scope, subs, &|_, _| {});
                    out.subprograms.extend(s.map(|s| (seen(&inst), s)));
                }
                (DeclKind::InterfacePackage { .. }, a) => {
                    let site = match a {
                        Some(ty::Actual::Package(c)) => c.clone(),
                        _ => Container::Decl(seen(&from)),
                    };
                    todo.push((Container::Decl(seen(&inst)), site));
                }
                _ => {}
            }
        }
    }
    out
}

/// Whether the package `site` can be the actual of the generic package
/// `formal`: not when both are known to be instances of different packages
/// (LRM 6.5.7.2), which typing reports. A design entity can pass such an
/// actual on to an instance of itself, each time as the generic of another
/// instance, so nothing would bound how deep the packages nest.
pub(super) fn instance_for(
    db: &dyn Db,
    project: Project,
    formal: &DeclKey,
    site: &Container,
) -> bool {
    let of = |c: &Container| match &ty::instance_types(db, project, c.clone()).of {
        Some(Uninstantiated::Package(Container::Decl(k))) => {
            Some(Container::Decl(k.uninstantiated()))
        }
        Some(Uninstantiated::Package(c)) => Some(c.clone()),
        _ => None,
    };
    match (of(&Container::Decl(formal.clone())), of(site)) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

/// The base type `t` denotes where `scope` is visible: of a generic type,
/// that of its actual.
fn base(t: &Ty, scope: Option<&Arc<TypeScope>>) -> Ty {
    let (mut t, mut scope) = (t, scope);
    while let Ty::Decl(k) = t
        && let Some(a) = scope.and_then(|s| s.get(k))
    {
        (t, scope) = (&a.subtype.base, a.scope.as_ref());
    }
    t.clone()
}

/// The subprogram a generic subprogram denotes (LRM 6.5.4, 14.3.3.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SubActual {
    Declared(DeclKey),
    /// The predefined operation `name` of the type `of` with this number of
    /// parameters.
    Predefined {
        of: Ty,
        name: Name,
        params: u32,
    },
}

/// The subprograms typing chose for the generic subprograms of the maps of
/// an arena, by the name of the instantiated unit, none for a block
/// statement, and the formal.
pub(super) type Chosen = FastMap<(Option<ExprId>, DeclKey), Overload>;

/// What the generic types and subprograms visible in the block being
/// elaborated denote, and what typing chose for the maps in it.
#[derive(Default)]
pub(super) struct Typing {
    pub(super) types: Option<Arc<TypeScope>>,
    pub(super) subs: FastMap<DeclKey, SubActual>,
    pub(super) chosen: Chosen,
}

impl Typing {
    /// For the statement part `arena` of a design entity with the header `h`.
    pub(super) fn new(db: &dyn Db, project: Project, h: &Header, arena: Arena) -> Self {
        let mut new = Self {
            types: h.types.clone(),
            ..Self::default()
        };
        new.subprograms(&h.generics);
        let typed = crate::infer::infer_arena(db, project, arena);
        let list = typed.map_subprograms.iter();
        new.chosen = list.map(|(e, k, o)| ((*e, k.clone()), o.clone())).collect();
        new
    }

    /// Add the generic subprograms among `generics`. Those of an inner block
    /// have keys of their own, which mean nothing outside it.
    pub(super) fn subprograms(&mut self, generics: &[(DeclKey, Generic)]) {
        for (k, g) in generics {
            if let Generic::Subprogram(s) = g {
                self.subs.insert(k.clone(), s.clone());
            }
        }
    }

    /// For the map of the instance whose unit is named `at`, or of a block
    /// statement.
    pub(super) fn scope(&self, at: Option<ExprId>) -> Scope<'_> {
        Scope {
            types: self.types.as_ref(),
            subs: &self.subs,
            chosen: &self.chosen,
            at,
        }
    }
}

/// What a generic map is read with, for the generics that are types and
/// subprograms.
#[derive(Clone, Copy)]
pub(super) struct Scope<'x> {
    pub(super) types: Option<&'x Arc<TypeScope>>,
    /// What the generic subprograms visible at the map denote.
    pub(super) subs: &'x FastMap<DeclKey, SubActual>,
    pub(super) chosen: &'x Chosen,
    /// The name of the instantiated unit, none for a block statement.
    pub(super) at: Option<ExprId>,
}

impl Scope<'_> {
    /// What the generic subprogram `formal` denotes by the map.
    pub(super) fn chosen(
        &self,
        db: &dyn Db,
        project: Project,
        formal: &DeclKey,
    ) -> Option<SubActual> {
        let o = self.chosen.get(&(self.at, formal.clone()))?;
        denoted(db, project, o, self.types, self.subs, &|_, _| {})
    }
}

/// The subprogram `o` denotes where the generic types and subprograms of
/// `types` and `subs` are visible: through aliases and generic subprograms,
/// those of package instances included. None where a generic subprogram
/// denotes none that is known. `seen` gives what the generic map of an
/// instance names as the instances around it have it, where typing does not
/// know these.
pub(crate) fn denoted(
    db: &dyn Db,
    project: Project,
    o: &Overload,
    types: Option<&Arc<TypeScope>>,
    subs: &FastMap<DeclKey, SubActual>,
    seen: &dyn Fn(&Container, &mut DeclKey),
) -> Option<SubActual> {
    let mut o = o.clone();
    let mut met = crate::base::FastSet::default();
    loop {
        let k = match o {
            Overload::Decl(k) => k,
            Overload::Implicit(t, i) => {
                let ops = ty::implicit_ops(db, project, &t);
                let op = ops.get(i as usize)?;
                return Some(SubActual::Predefined {
                    of: base(&t, types),
                    name: op.name.clone(),
                    params: op.params.len() as u32,
                });
            }
        };
        // An alias stands after what it names.
        if let DeclTy::Alias(AliasTy::Subprogram { target, .. }) = ty::decl_type(db, project, &k) {
            o = target;
            continue;
        }
        if !matches!(
            ty::decl_kind(db, &k),
            Some(DeclKind::InterfaceSubprogram { .. })
        ) {
            return Some(SubActual::Declared(k));
        }
        let known = subs.get(&k);
        if let Some(s) = known.or_else(|| types?.subprogram(&k)) {
            return Some(s.clone());
        }
        // A generic of a package instance: what typing chose where that is
        // declared, which is before what names it unless the declarations
        // have an error.
        let site = &k.instance.as_ref()?.container;
        if !met.insert(k.clone()) {
            return None;
        }
        let info = crate::eval::instance_info_query(db, project, site.clone());
        let generic = k.uninstantiated();
        let (_, next) = info.subprograms.iter().find(|(f, _)| *f == generic)?;
        o = next.clone();
        if let Overload::Decl(k) = &mut o {
            seen(site, k);
        }
        if let Container::Decl(site) = site {
            ty::seen_overload(db, project, site, &mut o);
        }
    }
}

/// The component of a component instance (LRM 11.7.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Component {
    pub key: DeclKey,
    /// Its generics and ports with what the maps of the instance give them.
    pub generics: Arc<[(DeclKey, Generic)]>,
    pub ports: Arc<[(DeclKey, Result<Sub, Stop>)]>,
    pub types: Option<Arc<TypeScope>>,
    /// What each port of the bound design entity is associated with, in
    /// order; empty for an unbound instance.
    pub bound: Arc<[BoundPort]>,
    /// The same for its generics.
    pub bound_generics: Arc<[BoundPort]>,
}

/// The association of a generic or port of a bound design entity by the
/// binding of a component instance (LRM 7.3.2.3, 7.3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoundPort {
    /// With nothing.
    Open,
    /// With the generic or port of the component at this position.
    Local(u32),
    /// With this expression of the unit that holds the binding, which is no
    /// generic or port of the component; or, with none, by its parts.
    Other(Option<(UnitSource, ExprId)>),
}

/// One instance of the hierarchy as the walk met it.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub header: Header,
    pub cut: Cut,
    /// The node of each instance of its statement parts, in the order the
    /// walk met them; none for one the limits refused. An instance the walk
    /// did not meet, as within a block refused, has no entry.
    pub kids: Vec<Option<u32>>,
}

/// What the walk elaborates of the statements of an instance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) struct Cut {
    /// None of its instances: they are beyond the limit on depth.
    pub deep: bool,
    /// How many of its instances and blocks the limit on instances leaves,
    /// in the order the walk meets them; none where it leaves all.
    pub admitted: Option<u32>,
}

/// Give the generic `k` its value in `env`.
pub(super) fn bind(env: &mut Env, k: &DeclKey, g: &Generic) {
    match g {
        Generic::Value(v) => {
            env.decls.insert(k.clone(), DeclVal::Constant(v.clone()));
        }
        Generic::Type { sub, .. } => {
            env.decls
                .insert(k.clone(), DeclVal::Subtype(Ok(sub.clone())));
        }
        Generic::Package(p) => env.bind_package(Container::Decl(k.clone()), p),
        Generic::Subprogram(_) | Generic::Other => {}
    }
}

/// Bind the generic package `k` of a design entity to `p`, which the
/// instance above it passed. With `externals`, the project has external
/// names, and how far above the home of `p` is matters.
pub(super) fn bind_passed(
    env: &mut Env,
    k: &DeclKey,
    p: &crate::eval::PackageActual,
    externals: bool,
) {
    let site = Container::Decl(k.clone());
    if externals {
        env.bind_passed(site, p);
    } else {
        env.bind_package(site, p);
    }
}

/// The evaluators of a design entity in the environment of one of its
/// blocks, made again from what elaboration kept.
pub(crate) struct Replay<'a> {
    db: &'a dyn Db,
    project: Project,
    cxs: Contexts,
    rec: super::external::Rec,
    arch: UnitSource,
    env: Rc<Env>,
    /// The path of the block entered from the design entity.
    rel: String,
    evs: FastMap<Arena, Ev<'a>>,
    /// The evaluator of a component of a package instance.
    component: Option<Ev<'a>>,
    /// The evaluator last used within a package instance, in its
    /// environment.
    instance: Option<(Container, Arena, Rc<Env>, Ev<'a>)>,
    /// The subprograms the process entered declares, as [`Replay::enter_body`]
    /// elaborates them, and the others it is a parent of.
    bodies: Bodies<'a>,
    shared: Shared<'a>,
    /// The environment of the block around the process entered.
    block: Option<Rc<Env>>,
    /// Which of `bodies` or `shared` has the subprogram entered, and the
    /// package instance of that.
    within: Option<(bool, Option<Arc<Instance>>)>,
}

/// What [`Replay::leave`] needs to leave a block.
pub(crate) struct Outer {
    env: Rc<Env>,
    rel: usize,
}

impl<'a> Replay<'a> {
    /// The block of the design entity elaborated with `h`, whose declarative
    /// parts are `parts`.
    pub(crate) fn new(db: &'a dyn Db, project: Project, h: &Header, parts: &[Typed]) -> Self {
        let rec = super::external::Rec::new(db, project, h);
        let mut env = Env {
            ext: rec.map(""),
            ..Env::default()
        };
        if let Some(x) = &h.ext {
            if !x.lib.is_empty() {
                env.lib = Some(x.lib.map.clone());
            }
            let aliases = x.aliases.iter().map(|(k, _, s)| (k.clone(), s.clone()));
            env.aliases.extend(aliases);
        }
        for (k, g) in h.generics.iter() {
            match g {
                Generic::Package(p) => bind_passed(&mut env, k, p, rec.on),
                g => bind(&mut env, k, g),
            }
        }
        for (k, s) in h.ports.iter() {
            env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
        }
        for t in parts {
            extend(&mut env, t);
        }
        Self {
            db,
            project,
            cxs: Contexts::default(),
            rec,
            arch: h.arch,
            env: Rc::new(env),
            rel: String::new(),
            evs: FastMap::default(),
            component: None,
            instance: None,
            bodies: Bodies::new(db, project),
            shared: Shared::default(),
            block: None,
            within: None,
        }
    }

    /// Enter a block within the one entered: that of the statement `label`,
    /// for the value `index` of a generate parameter, with the declarative
    /// parts `parts`. [`Replay::leave`] takes what this gives.
    pub(crate) fn enter(&mut self, parts: &[Typed], label: &Name, index: Option<&str>) -> Outer {
        let rel = self.rel.len();
        self.rel.push(':');
        self.rel.push_str(&super::walk::segment(label));
        if let Some(i) = index {
            self.rel.push_str(&format!("({i})"));
        }
        let mut env = Env::inside(self.env.clone());
        env.ext = self.rec.map(&self.rel);
        for t in parts {
            for (k, g) in &t.generics {
                bind(&mut env, k, g);
            }
            for (k, s) in &t.ports {
                env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
            }
            extend(&mut env, t);
        }
        let env = std::mem::replace(&mut self.env, Rc::new(env));
        Outer { env, rel }
    }

    pub(crate) fn leave(&mut self, outer: Outer) {
        self.env = outer.env;
        self.rel.truncate(outer.rel);
    }

    /// Enter a process of the block entered, the declarations and statements of
    /// which are `arena`: they are elaborated for each block that has the
    /// process (LRM 14.5.3). [`Replay::leave_process`] takes what this gives.
    pub(crate) fn enter_process(&mut self, arena: Arena) -> Outer {
        let (db, project) = (self.db, self.project);
        let env = Rc::new(Env::inside(self.env.clone()));
        let mut ev = Ev::elaborating(db, project, arena, env, &mut self.cxs);
        super::block::process_part(db, project, arena, &mut ev);
        let env = ev.env_rc().unwrap_or_else(|| self.env.clone());
        self.evs.insert(arena, ev);
        let rel = self.rel.len();
        let env = std::mem::replace(&mut self.env, env);
        self.block = Some(env.clone());
        Outer { env, rel }
    }

    /// Leave a process: nothing of its declarations and of those of the
    /// subprograms in it holds in another block.
    pub(crate) fn leave_process(&mut self, outer: Outer) {
        let part = |a: &Arena| matches!(a, Arena::Unit(_) | Arena::Body(BodyId::Concurrent(_)));
        self.evs.retain(|a, _| part(a));
        self.bodies = Bodies::new(self.db, self.project);
        self.block = None;
        self.leave(outer);
    }

    /// Enter a call of the subprogram with the body `arena`, whose parameters
    /// are `parameters`: its declarative part is elaborated for each call
    /// (LRM 14.6). It is one of the package instance `site`, if any. What is
    /// written in the body can be evaluated until [`Replay::leave_subprogram`];
    /// none when evaluation does not follow the instance.
    pub(crate) fn enter_subprogram(
        &mut self,
        arena: Arena,
        site: Option<(&Container, Rc<ty::Subst<'a>>)>,
        parameters: Vec<(DeclKey, DeclVal)>,
    ) -> Option<Outer> {
        let (db, project) = (self.db, self.project);
        let mut env = Env::inside(self.env.clone());
        env.decls.extend(parameters);
        env.holder = site.as_ref().map(|(c, _)| (arena, (*c).clone()));
        let env = Rc::new(env);
        let mut ev = match site {
            None => Ev::elaborating(db, project, arena, env, &mut self.cxs),
            Some((c, seen)) => {
                let mut ev = Ev::in_instance(db, project, c, arena, &[], env, &mut self.cxs)?;
                ev.seen = Some(seen);
                ev
            }
        };
        ev.views = true;
        ev.forget_all();
        super::block::process_part(db, project, arena, &mut ev);
        let env = ev.env_rc().unwrap_or_else(|| self.env.clone());
        self.evs.insert(arena, ev);
        let env = std::mem::replace(&mut self.env, env);
        Some(Outer {
            env,
            rel: self.rel.len(),
        })
    }

    /// Enter the subprogram body that the name `l` is in from the process
    /// entered, for the names in it that hold in every call: what it and the
    /// bodies around it declare is evaluated without their parameters. `seen`
    /// is for the package instance it is of. [`Replay::leave_body`] takes what
    /// this gives, which is none where evaluation does not follow the instance.
    pub(crate) fn enter_body(
        &mut self,
        l: &super::process::Lsp,
        seen: Option<Rc<ty::Subst<'a>>>,
    ) -> Option<Outer> {
        let process = super::local::process_around(self.db, l.arena);
        if let Some(at) = process
            && !self.bodies.is_kept(at)
        {
            let env = super::local::kept(self.ev_in(at, self.env.clone()));
            self.bodies.keep(at, env);
        }
        let block = self.block.as_ref().unwrap_or(&self.env);
        let bodies = match process {
            Some(_) => &mut self.bodies,
            None => self.shared.of(self.db, self.project, block),
        };
        let env = bodies.enter(l, block, seen, &mut self.cxs)?;
        self.within = Some((process.is_none(), l.site.clone()));
        let env = std::mem::replace(&mut self.env, env);
        Some(Outer {
            env,
            rel: self.rel.len(),
        })
    }

    /// Whether a body is entered by [`Self::enter_body`].
    pub(crate) fn is_in_body(&self) -> bool {
        self.within.is_some()
    }

    pub(crate) fn leave_body(&mut self, outer: Outer) {
        self.within = None;
        self.leave(outer);
    }

    /// Leave the subprogram with the body `arena`.
    pub(crate) fn leave_subprogram(&mut self, arena: Arena, outer: Outer) {
        self.evs.remove(&arena);
        self.leave(outer);
    }

    /// Keep what the process or subprogram with the body `arena` declares for
    /// the subprograms declared in it.
    pub(crate) fn keep(&mut self, arena: Arena) {
        let declared = self.ev(arena).declared();
        let mut env = Env::inside(self.env.clone());
        env.decls.extend(declared);
        self.env = Rc::new(env);
    }

    /// The evaluator of `arena`, the declaration or the body of the package
    /// instance `site`, with the values of that instance. None when
    /// evaluation does not follow the instance.
    pub(crate) fn inside(&mut self, site: &Container, arena: Arena) -> Option<&mut Ev<'a>> {
        let last = self.instance.as_ref();
        if last.is_none_or(|(s, a, env, _)| s != site || *a != arena || !Rc::ptr_eq(env, &self.env))
        {
            let env = self.env.clone();
            let (db, project) = (self.db, self.project);
            let ev = Ev::in_instance(db, project, site, arena, &[], env.clone(), &mut self.cxs)?;
            self.instance = Some((site.clone(), arena, env, ev));
        }
        let ev = self.instance.as_mut().map(|(.., ev)| ev)?;
        ev.global = false;
        Some(ev)
    }

    /// The evaluator of `arena` in the block entered. The issues it finds
    /// are elaboration's to report, or of no consequence there.
    pub(crate) fn ev(&mut self, arena: Arena) -> &mut Ev<'a> {
        let env = self.env.clone();
        self.ev_in(arena, env)
    }

    fn ev_in(&mut self, arena: Arena, env: Rc<Env>) -> &mut Ev<'a> {
        let (db, project) = (self.db, self.project);
        if let Some((shared, site)) = &self.within
            && let key = (arena, site.clone())
            && let Some(ev) = match shared {
                true => self.shared.ev(&key),
                false => self.bodies.evs.get_mut(&key),
            }
        {
            ev.global = false;
            return ev;
        }
        let ev = match self.evs.entry(arena) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => e.insert(Ev::elaborating(
                db,
                project,
                arena,
                env.clone(),
                &mut self.cxs,
            )),
        };
        if ev.env_rc().is_none_or(|e| !Rc::ptr_eq(&e, &env)) {
            ev.set_env(env);
        }
        ev.global = false;
        ev
    }

    /// The evaluator of the declaration of the component `c` with its
    /// generics and ports as an instance in the block entered has them (LRM
    /// 11.7.2): see [`super::block::Elab::locals`].
    pub(crate) fn component(&mut self, c: &Component) -> Option<&mut Ev<'a>> {
        let own = c.key.arena == Arena::Unit(self.arch);
        let mut env = if own || c.key.instance.is_some() {
            Env::inside(self.env.clone())
        } else {
            Env {
                lib: self.env.lib_values(),
                ..Env::default()
            }
        };
        for (k, g) in c.generics.iter() {
            bind(&mut env, k, g);
        }
        for (k, s) in c.ports.iter() {
            env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
        }
        let env = Rc::new(env);
        let Some(i) = &c.key.instance else {
            return Some(self.ev_in(c.key.arena, env));
        };
        let table = {
            let (file, ast, key) = crate::infer::split(c.key.arena);
            crate::resolve::table_query(self.db, file, ast, key)
        };
        let formals: Vec<_> = c
            .generics
            .iter()
            .map(|(k, _)| k)
            .chain(c.ports.iter().map(|(k, _)| k))
            .filter_map(|k| table.find(k))
            .collect();
        self.component = Ev::in_instance(
            self.db,
            self.project,
            &i.container,
            c.key.arena,
            &formals,
            env,
            &mut self.cxs,
        );
        let ev = self.component.as_mut()?;
        ev.global = false;
        Some(ev)
    }
}

/// Add what the declarative part `t` declares to `env`.
fn extend(env: &mut Env, t: &Typed) {
    for (c, p) in &t.packages {
        env.bind_package(c.clone(), p);
    }
    env.decls.extend(t.decls.iter().cloned());
    env.aliases.extend(t.aliases.iter().cloned());
}
