//! Concurrent statements and the association lists of the generic and port
//! maps of component instances, entity instances and block statements
//! (LRM 1076-2008 6.5.6.2, 6.5.6.3, 6.5.7, 11.2, 11.6, 11.7).
//!
//! A map is checked against the interface list of the component, entity
//! or block it belongs to, read from its item tree:
//!
//! - each association names its formal by position or by name; a named
//!   formal is the whole interface object, a subelement or slice of it (an
//!   individual association), or a conversion applied to either;
//! - each formal is associated once, as a whole or by individual
//!   associations in one contiguous sequence, and no positional actual is
//!   left over;
//! - the actual of a generic type is a subtype indication, of a generic
//!   subprogram a subprogram of conforming profile, of a generic package
//!   an instance of its package, and of a generic constant or a port an
//!   expression of the formal's type, with the generic types of the
//!   instance replaced by their actuals;
//! - a port not of mode in takes a static signal name, whose mode, if it
//!   is a port, admits the formal's mode; a port of mode in may take any
//!   expression;
//! - a formal without an actual has a default, and a port of another mode
//!   than in without one is of a fully constrained subtype.
//!
//! The statement rules of the equivalent process of a concurrent
//! statement are those of [`super::stmt`]; the rules here are those of the
//! concurrent forms themselves: guarded assignments, guarded targets and
//! null waveform elements (LRM 11.6).
//!
//! Configuration instances are left to the configuration slice
//! (`association`). Which index values an individual association covers
//! needs evaluation, and elaboration checks it.
use super::code;
use super::engine::{Engine, Want};
use super::generic::{Untold, settle, subprogram_default};
use super::model::{Deferral, Fact, KeyIssue, Via};
use super::stmt::{Denotes, ObjClass, Origin, mode_word, what};
use crate::base::Name;
use crate::hir::{
    self, Actual, Assoc, DeclKind, EntryKind, Expr, ExprId, InstantiatedUnit, ItemTree, ListKind,
    Literal, Mode, Owner as RegionOwner, RegionId, StmtId, StmtKind, SubprogramDefault, Waveform,
    Waveforms,
};
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, Res};
use crate::ty::{self, Class, DeclTy, InstanceTypes, Lang, Profile, Ty, TypeKind};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// One formal of an interface list.
#[derive(Debug, Clone)]
struct Iface {
    key: DeclKey,
    kind: DeclKind,
}

impl Iface {
    fn name(&self) -> &Name {
        &self.key.name
    }
}

/// What a map belongs to: where formals left without an actual are
/// reported when the map is absent.
#[derive(Debug, Clone, Copy)]
enum Owner {
    /// An instance whose instantiated unit is named by this expression.
    Instance(ExprId),
    /// A block statement: at the formal's declaration.
    Block,
}

/// How the formal designator of an association names its formal (LRM
/// 6.5.7.1).
#[derive(Debug, Clone)]
enum Part {
    /// No formal part, or the name of the formal.
    Whole,
    /// A subelement or slice of the formal: `path` lists the record
    /// elements it selects up to the first index or slice, and `indexed`
    /// tells whether an index or slice of that element follows.
    Member { path: Vec<Name>, indexed: bool },
}

/// The formal part of an association: the simple name of the formal at
/// its root, how its formal designator names the formal, and whether a
/// conversion function or type conversion is applied to it.
#[derive(Debug, Clone)]
struct Named {
    root: ExprId,
    part: Part,
    conversion: bool,
}

/// One association of a formal.
#[derive(Debug, Clone)]
struct Slot {
    assoc: usize,
    part: Part,
    conversion: bool,
    /// The simple name of the formal in the formal part; None for a
    /// positional association.
    root: Option<ExprId>,
}

/// What the associations so far give of one formal, to tell in constant
/// time per association, for a bounded depth of record elements, whether a
/// new one associates a part again. Which indices of an array element are
/// given is not tracked.
#[derive(Debug, Default)]
struct Given {
    any: bool,
    whole: bool,
    /// The record elements given wholly.
    paths: HashSet<Vec<Name>>,
    /// The proper prefixes of the elements given wholly.
    prefixes: HashSet<Vec<Name>>,
    /// The elements of which an index or slice is given, and their
    /// prefixes.
    indexed: HashSet<Vec<Name>>,
}

impl Given {
    /// Record an association of `part`; whether it associates a part
    /// already associated: the whole formal, the same element, or an
    /// element within or around one given (LRM 6.5.7.1).
    fn add(&mut self, part: &Part) -> bool {
        let covered = |s: &Self, q: &[Name]| (1..=q.len()).any(|i| s.paths.contains(&q[..i]));
        let clash = match part {
            Part::Whole => self.any,
            Part::Member {
                path,
                indexed: true,
            } => self.whole || covered(self, path),
            Part::Member {
                path,
                indexed: false,
            } => {
                self.whole
                    || covered(self, path)
                    || self.prefixes.contains(path)
                    || self.indexed.contains(path)
            }
        };
        self.any = true;
        match part {
            Part::Whole => self.whole = true,
            Part::Member {
                path,
                indexed: true,
            } => {
                for i in 1..=path.len() {
                    self.indexed.insert(path[..i].to_vec());
                }
            }
            Part::Member {
                path,
                indexed: false,
            } => {
                for i in 1..path.len() {
                    self.prefixes.insert(path[..i].to_vec());
                }
                self.paths.insert(path.clone());
            }
        }
        clash
    }
}

/// The generic types, interface packages and generic type actuals of an
/// instance, by which the types of its formals are seen from the place of
/// the instance.
#[derive(Debug, Default)]
struct Actuals {
    /// Each generic type with the base type of its actual, None when the
    /// actual is missing or denotes no type.
    types: Vec<(Ty, Option<Ty>)>,
    /// The interface packages, whose types are known only through their
    /// actual.
    packages: Vec<DeclKey>,
    /// The subtype each generic type denotes and the instance each
    /// interface package denotes, by which the subtypes of the formals are
    /// substituted as those of an instantiated package or subprogram are
    /// (LRM 6.5.3, 6.5.5, 6.5.7.2).
    map: Arc<InstanceTypes>,
}

impl Actuals {
    /// The type `t` of a formal as seen from the instance, or None when it
    /// depends on a generic whose actual is not known here.
    fn ty(&self, t: &Ty) -> Option<Ty> {
        if let Some((_, a)) = self.types.iter().find(|(g, _)| g == t) {
            return a.clone();
        }
        if let Ty::Decl(k) = t
            && let Some(i) = &k.instance
            && let Container::Decl(c) = &i.container
            && self.packages.iter().any(|p| p == c)
        {
            return None;
        }
        Some(t.clone())
    }

    fn profile(&self, p: &Profile) -> Option<Profile> {
        let mut p = p.clone();
        for x in &mut p.params {
            x.subtype.base = self.ty(&x.subtype.base)?;
        }
        if let Some(r) = &mut p.result {
            r.base = self.ty(&r.base)?;
        }
        Some(p)
    }
}

/// The position of each formal by its uninstantiated key.
fn formal_index(formals: &[Iface]) -> HashMap<DeclKey, usize> {
    formals
        .iter()
        .enumerate()
        .map(|(i, f)| (f.key.uninstantiated(), i))
        .collect()
}

/// The associations of a map with the formals of an interface list.
struct Associations {
    /// Those of each formal.
    slots: Vec<Vec<Slot>>,
    /// Whether a formal name did not resolve or a positional actual was left
    /// over.
    faulty: bool,
    /// Per formal, whether its own associations are at fault.
    bad: Vec<bool>,
    /// The associations that name one of several generic subprograms of one
    /// designator, with these: the profile of the actual tells which, once
    /// the actuals of the generic types are known.
    later: Vec<(usize, Vec<usize>)>,
}

/// Where the interface lists of an instantiated unit are, and the package
/// instance a component is seen through (LRM 4.9).
struct Lists {
    arena: Arena,
    region: RegionId,
    through: Option<Arc<Instance>>,
}

impl Lists {
    /// Those of `region` of `arena`, seen through no instance.
    fn of(arena: Arena, region: RegionId) -> Self {
        Self {
            arena,
            region,
            through: None,
        }
    }
}

/// The interface objects, types, subprograms and packages of the `list`
/// interface list of a region of an arena, in order, as `through` has
/// them.
fn interfaces(db: &dyn crate::db::Db, of: &Lists, list: ListKind) -> Vec<Iface> {
    let Lists {
        arena,
        region,
        ref through,
    } = *of;
    let (file, ast, key) = super::split(arena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let read = |tree: &ItemTree| {
        let mut out = Vec::new();
        let Some(r) = tree.regions.get(region.0 as usize) else {
            return out;
        };
        for e in &r.entries {
            let EntryKind::Interface(l) = e.kind else {
                continue;
            };
            if tree.region(l).owner != RegionOwner::Interface(list) {
                continue;
            }
            for x in &tree.region(l).entries {
                if let EntryKind::Decl(d) = x.kind
                    && let Some(k) = table.key(d)
                {
                    out.push(Iface {
                        key: DeclKey {
                            instance: through.clone(),
                            ..k.clone()
                        },
                        kind: tree.decl(d).kind.clone(),
                    });
                }
            }
        }
        out
    };
    match arena {
        Arena::Unit(u) => read(&hir::item_tree(db, u)),
        Arena::Body(b) => read(&hir::body(db, b).locals),
    }
}

impl Engine<'_> {
    /// A diagnostic at an expression that keeps the expression's fact.
    fn conc_issue(&mut self, code: &'static str, e: ExprId, message: String) {
        self.expr_issue(code, e, message);
    }

    /// The generic and port maps of a component, entity or configuration
    /// instance; those of a configuration instance associate the formals of
    /// the entity at the root of its hierarchy (LRM 7.3.2.2, 11.7.1).
    pub(super) fn conc_instance(
        &mut self,
        unit: &InstantiatedUnit,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
    ) {
        let name = match unit {
            InstantiatedUnit::Component { name, .. }
            | InstantiatedUnit::Entity { name, .. }
            | InstantiatedUnit::Configuration(name) => *name,
        };
        let Some(lists) = self.conc_interface_region(name) else {
            return self.conc_defer(generic_map, port_map, Deferral::Context);
        };
        self.conc_maps(&lists, generic_map, port_map, Owner::Instance(name));
    }

    /// The generic map of a binding indication whose entity aspect names
    /// the entity or configuration `name` (LRM 7.3.2.1, 7.3.2.2): each
    /// actual associated as a whole with a generic constant has the type of
    /// that formal, and that of a generic package is an instance of its
    /// package. A formal left without an actual takes the default rules
    /// of elaboration (7.3.3), so completeness is not judged here; any other
    /// actual is deferred.
    pub(super) fn conc_binding_generics(&mut self, name: ExprId, map: &[Assoc]) {
        let Some(lists) = self.conc_interface_region(name) else {
            return self.conc_defer(Some(map), None, Deferral::Association);
        };
        self.conc_generics_of(&lists, map);
    }

    /// The generic map `map` of a binding indication whose formals are the
    /// generics of the interface list `region` of `arena`.
    pub(super) fn conc_bound_generics(&mut self, arena: Arena, region: RegionId, map: &[Assoc]) {
        self.conc_generics_of(&Lists::of(arena, region), map);
    }

    fn conc_generics_of(&mut self, lists: &Lists, map: &[Assoc]) {
        let formals = interfaces(self.db, lists, ListKind::Generic);
        let mut actuals = Actuals::default();
        for f in &formals {
            match f.kind {
                DeclKind::InterfaceType => {
                    if let DeclTy::Type(d) = ty::decl_type(self.db, self.project, &f.key) {
                        actuals.types.push((d.ty, None));
                    }
                }
                DeclKind::InterfacePackage { .. } => actuals.packages.push(f.key.clone()),
                _ => {}
            }
        }
        let Associations { slots, .. } = self.conc_associate(&formals, map, ListKind::Generic);
        let mut typed = vec![false; map.len()];
        for (f, slots) in formals.iter().zip(&slots) {
            for s in slots {
                let Actual::Expr(x) = &map[s.assoc].actual else {
                    continue;
                };
                if !matches!(s.part, Part::Whole) || s.conversion {
                    continue;
                }
                // The actual of a generic type is a subtype indication, typed
                // as in an instance (LRM 6.5.7.2).
                if f.kind == DeclKind::InterfaceType {
                    self.conc_type_actual(f, *x, &mut actuals);
                    typed[s.assoc] = true;
                    continue;
                }
                // That of a generic package is an instance of its package
                // (LRM 6.5.7.2), whatever the generics before it are.
                if matches!(f.kind, DeclKind::InterfacePackage { .. }) {
                    let formal = ty::Formal {
                        key: f.key.clone(),
                        kind: f.kind.clone(),
                    };
                    let at = ty::Associating::Map(actuals.map.clone());
                    let before = self.out.issues.len();
                    self.package_actual(at, &formal, *x);
                    typed[s.assoc] = self.out.issues.len() > before;
                    continue;
                }
                if !matches!(f.kind, DeclKind::InterfaceObject { .. }) {
                    continue;
                }
                if let Some(t) = self.conc_formal_subtype(f, &actuals) {
                    self.check(*x, &Want::Ty(t.base));
                    typed[s.assoc] = true;
                }
            }
        }
        for (a, done) in map.iter().zip(typed) {
            if let (Actual::Expr(x) | Actual::Inertial(x), false) = (&a.actual, done) {
                self.defer_tree(*x, Deferral::Association);
            }
        }
    }

    /// Type the actual `x` of the generic type `f` and record the
    /// subtype it denotes for the formals that follow. An actual that
    /// denotes no subtype, as one whose constraint does not fit, leaves the
    /// formals of its type unjudged.
    fn conc_type_actual(&mut self, f: &Iface, x: ExprId, actuals: &mut Actuals) {
        let sub = self.type_actual(x);
        let t = sub.as_ref().and_then(|_| self.mark(self.actual_mark(x)));
        if let DeclTy::Type(d) = ty::decl_type(self.db, self.project, &f.key)
            && let Some(slot) = actuals.types.iter_mut().find(|(g, _)| *g == d.ty)
        {
            if let (Some(_), Ty::Decl(g), Some(s)) = (&t, &d.ty, sub) {
                let a = ty::Actual::Type(Box::new(s));
                Arc::make_mut(&mut actuals.map).actuals.push((g.clone(), a));
            }
            slot.1 = t;
        }
    }

    /// `label : name ;` that names a component: an instance without maps.
    /// Any other unit named so is reported by name resolution.
    pub(super) fn conc_bare_instance(&mut self, name: ExprId) {
        if !matches!(self.res.get(&name), Some(Res::Def(Def::Decl(_)))) {
            return;
        }
        if let Some(lists) = self.conc_interface_region(name) {
            self.conc_maps(&lists, None, None, Owner::Instance(name));
        }
    }

    /// The generic and port maps of a block statement, whose header is the
    /// region `region` of the unit's item tree.
    pub(super) fn conc_block(
        &mut self,
        unit: Arena,
        region: RegionId,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
    ) {
        let lists = Lists::of(unit, region);
        self.conc_maps(&lists, generic_map, port_map, Owner::Block);
    }

    /// Where the interface lists of the unit an instance names are: a
    /// component declaration's region, or an entity's root region.
    fn conc_interface_region(&mut self, name: ExprId) -> Option<Lists> {
        let entity = |u| Lists::of(Arena::Unit(u), ItemTree::ROOT);
        match self.res.get(&name)? {
            Res::Def(Def::Unit(u)) => {
                let u = *u;
                match crate::resolve::unit_id(self.db, u).map(|i| i.kind)? {
                    crate::index::UnitKind::Entity => Some(entity(u)),
                    crate::index::UnitKind::Configuration => {
                        let target = crate::index::context_of(self.db, self.project, u)
                            .target
                            .clone()?;
                        match crate::index::lookup_unit(
                            self.db,
                            self.project,
                            target.library,
                            crate::index::Expect::Entity,
                            target.primary,
                            None,
                        ) {
                            crate::index::UnitLookup::Found(_, e) => Some(entity(e)),
                            _ => None,
                        }
                    }
                    _ => None,
                }
            }
            // The types of the formals of a component seen through a package
            // instance are those of the instance (LRM 4.9).
            Res::Def(d @ Def::Decl(_)) => {
                let k = crate::resolve::component_of(self.db, self.project, d)?;
                let through = k.instance.clone();
                let k = k.uninstantiated();
                let (file, ast, key) = super::split(k.arena);
                let table = crate::resolve::table_query(self.db, file, ast, key);
                let d = table.find(&k)?;
                let decl = match k.arena {
                    Arena::Unit(u) => hir::item_tree(self.db, u).decl(d).clone(),
                    Arena::Body(b) => hir::body(self.db, b).locals.decl(d).clone(),
                };
                match decl.kind {
                    DeclKind::Component => Some(Lists {
                        arena: k.arena,
                        region: decl.region?,
                        through,
                    }),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn conc_defer(&mut self, gm: Option<&[Assoc]>, pm: Option<&[Assoc]>, why: Deferral) {
        for a in gm.into_iter().chain(pm).flatten() {
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                self.defer_tree(x, why);
            }
        }
    }

    fn conc_maps(
        &mut self,
        lists: &Lists,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
        owner: Owner,
    ) {
        let generics = interfaces(self.db, lists, ListKind::Generic);
        let ports = interfaces(self.db, lists, ListKind::Port);
        let mut actuals = Actuals::default();
        // A map for a list the unit does not have is reported by name
        // resolution, at its formals.
        if !generics.is_empty() || generic_map.is_some_and(|m| !m.is_empty()) {
            self.conc_generic_map(&generics, generic_map, owner, &mut actuals);
        }
        if !ports.is_empty() || port_map.is_some_and(|m| !m.is_empty()) {
            self.conc_port_map(&ports, port_map, owner, &actuals);
        }
    }

    // Associations.

    /// The formal part of a named association; None for a formal part
    /// whose formal did not resolve, which name resolution reported.
    fn conc_named(&self, f: ExprId) -> Option<Named> {
        if let Some((root, part)) = self.conc_designator_of(f) {
            return Some(Named {
                root,
                part,
                conversion: false,
            });
        }
        // `f(formal)` or `t(formal)`: a conversion of the formal designator.
        let Expr::Apply { args, .. } = self.src.expr(f) else {
            return None;
        };
        let [a] = args.as_slice() else { return None };
        let (Actual::Expr(x), None) = (&a.actual, a.formal) else {
            return None;
        };
        let (root, part) = self.conc_designator_of(*x)?;
        Some(Named {
            root,
            part,
            conversion: true,
        })
    }

    /// A formal designator: the name of a formal, or a subelement or slice
    /// of it, followed through its prefixes to the name of the formal.
    fn conc_designator_of(&self, f: ExprId) -> Option<(ExprId, Part)> {
        let mut path = Vec::new();
        let mut indexed = false;
        let mut e = f;
        loop {
            match self.src.expr(e) {
                Expr::Name(_) => {
                    if !matches!(self.res.get(&e), Some(Res::Formal(_))) {
                        return None;
                    }
                    if e == f {
                        return Some((e, Part::Whole));
                    }
                    path.reverse();
                    return Some((e, Part::Member { path, indexed }));
                }
                Expr::Selected {
                    prefix,
                    suffix: Some(n),
                    all: false,
                } => {
                    path.push(n.clone());
                    e = *prefix;
                }
                // The elements selected beyond an index or slice are
                // not tracked.
                Expr::Apply { prefix, .. } => {
                    path.clear();
                    indexed = true;
                    e = *prefix;
                }
                _ => return None,
            }
        }
    }

    /// The associations of each formal of a map, and the diagnostics of
    /// associating more than once, of a positional actual left over and
    /// of individual associations out of sequence, each formal reported at
    /// most once. After a fault a formal left without an actual is not
    /// reported, as the fault may have been meant for it, and the coverage of
    /// a formal whose own associations are at fault is not judged.
    fn conc_associate(&mut self, formals: &[Iface], map: &[Assoc], list: ListKind) -> Associations {
        let (twice, words, clause) = match list {
            ListKind::Generic => (code::ASSOCIATION, "generic", "6.5.7.2"),
            _ => (code::PORT_ASSOCIATION, "port", "6.5.7.3"),
        };
        let mut slots: Vec<Vec<Slot>> = vec![Vec::new(); formals.len()];
        let mut given: Vec<Given> = (0..formals.len()).map(|_| Given::default()).collect();
        let index = formal_index(formals);
        let first_named = map.iter().find_map(|x| x.formal);
        let mut named_seen = false;
        let mut faulty = false;
        let overloaded = super::generic::overloaded(formals.iter().map(|f| (f.name(), &f.kind)));
        let mut later = Vec::new();
        let mut bad = vec![false; formals.len()];
        let mut reported = vec![false; formals.len()];
        // The formal of the previous association, for contiguity.
        let mut previous: Option<usize> = None;
        for (i, a) in map.iter().enumerate() {
            let actual = match a.actual {
                Actual::Expr(x) | Actual::Inertial(x) => Some(x),
                _ => None,
            };
            let (f, named, at) = match a.formal {
                None => {
                    // Positional associations come first (LRM 6.5.7.1): the
                    // parser reports one after a named association.
                    if named_seen {
                        faulty = true;
                        if let Some(x) = actual {
                            self.defer_tree(x, Deferral::Context);
                        }
                        previous = None;
                        continue;
                    }
                    if i >= formals.len() {
                        let at = actual.or(first_named);
                        if let Some(at) = at {
                            self.conc_issue(
                                twice,
                                at,
                                format!(
                                    "too many actuals: the {words} list has {} {words}s (LRM {clause})",
                                    formals.len()
                                ),
                            );
                        }
                        faulty = true;
                        if let Some(x) = actual {
                            self.defer_tree(x, Deferral::Context);
                        }
                        previous = None;
                        continue;
                    }
                    (i, None, actual)
                }
                Some(fx) => {
                    named_seen = true;
                    let found = self.conc_named(fx).and_then(|named| {
                        let Some(Res::Formal(Some(Def::Decl(k)))) = self.res.get(&named.root)
                        else {
                            return None;
                        };
                        let k = k.uninstantiated();
                        let f = *index.get(&k)?;
                        Some((f, named))
                    });
                    // A formal that did not resolve leaves the sequence of the
                    // formal before it unbroken: it may name a part of it.
                    let Some((f, named)) = found else {
                        faulty = true;
                        if let Some(x) = actual {
                            self.defer_tree(x, Deferral::Context);
                        }
                        continue;
                    };
                    (f, Some(named), Some(fx))
                }
            };
            if let Some(same) = overloaded.get(formals[f].name())
                && let Some(named) = &named
                && matches!(named.part, Part::Whole)
                && !named.conversion
            {
                later.push((i, same.clone()));
                previous = None;
                continue;
            }
            let (part, conversion, root) = match named {
                Some(n) => (n.part, n.conversion, Some(n.root)),
                None => (Part::Whole, false, None),
            };
            let n = formals[f].name().clone();
            let at = at.or(actual);
            let clash = given[f].add(&part);
            if clash
                || (matches!(part, Part::Member { .. })
                    && !slots[f].is_empty()
                    && previous != Some(f))
            {
                bad[f] = true;
            }
            if clash {
                if let Some(at) = at
                    && !std::mem::replace(&mut reported[f], true)
                {
                    self.conc_issue(
                        twice,
                        at,
                        format!("{words} {n} is associated more than once (LRM {clause})"),
                    );
                }
            } else if matches!(part, Part::Member { .. })
                && !slots[f].is_empty()
                && previous != Some(f)
                && let Some(at) = at
                && !std::mem::replace(&mut reported[f], true)
            {
                self.conc_issue(
                    twice,
                    at,
                    format!(
                        "the individual associations of {words} {n} must form one contiguous sequence (LRM 6.5.7.1)"
                    ),
                );
            }
            previous = Some(f);
            slots[f].push(Slot {
                assoc: i,
                part,
                conversion,
                root,
            });
        }
        Associations {
            slots,
            faulty,
            bad,
            later,
        }
    }

    /// Where a formal without an actual is reported: at the association
    /// that leaves it open, or at the map, or where the instance names its
    /// unit; None for a block without the map, whose formals are reported
    /// at their declaration.
    fn conc_anchor(
        &self,
        map: Option<&[Assoc]>,
        slot: Option<&Slot>,
        owner: Owner,
    ) -> Option<ExprId> {
        if let (Some(m), Some(s)) = (map, slot)
            && let Some(f) = m.get(s.assoc).and_then(|a| a.formal)
        {
            return Some(f);
        }
        let first = map.and_then(|m| {
            m.iter().find_map(|a| match a.actual {
                _ if a.formal.is_some() => a.formal,
                Actual::Expr(x) | Actual::Inertial(x) => Some(x),
                _ => None,
            })
        });
        match (first, owner) {
            (Some(e), _) => Some(e),
            (None, Owner::Instance(name)) => Some(name),
            (None, Owner::Block) => None,
        }
    }

    fn conc_missing(
        &mut self,
        code: &'static str,
        map: Option<&[Assoc]>,
        slot: Option<&Slot>,
        owner: Owner,
        formal: &Iface,
        message: String,
    ) {
        let missing = (formal.key.uninstantiated(), code, message.clone());
        self.out.missing.push(missing);
        match self.conc_anchor(map, slot, owner) {
            Some(at) => self.conc_issue(code, at, message),
            None => self.out.key_issues.push(KeyIssue {
                code,
                decl: formal.key.clone(),
                message,
            }),
        }
    }

    /// Whether the individual associations of a record formal leave a
    /// subelement out: the first one, written as its element path, when
    /// every association names a record element of the formal. An element
    /// with indexed or sliced associations counts as given, since whether
    /// they cover it is not judged here.
    fn conc_uncovered(&mut self, t: &Ty, slots: &[Slot]) -> Option<String> {
        let mut given: HashSet<&[Name]> = HashSet::new();
        let mut through: HashSet<&[Name]> = HashSet::new();
        for s in slots {
            match &s.part {
                Part::Member { path, .. } if !path.is_empty() => {
                    given.insert(path);
                    for k in 1..path.len() {
                        through.insert(&path[..k]);
                    }
                }
                _ => return None,
            }
        }
        let mut path = Vec::new();
        self.conc_uncovered_in(t, &given, &through, &mut path)
            .then(|| {
                path.iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(".")
            })
    }

    /// Whether some subelement of record type `t`, reached by `path`, is
    /// neither given nor passed through; `path` then names it.
    fn conc_uncovered_in(
        &mut self,
        t: &Ty,
        given: &HashSet<&[Name]>,
        through: &HashSet<&[Name]>,
        path: &mut Vec<Name>,
    ) -> bool {
        let Some(def) = self.shared_def(t) else {
            return false;
        };
        let TypeKind::Record { fields } = &def.kind else {
            return false;
        };
        for (n, s) in fields.iter() {
            path.push(n.clone());
            if given.contains(path.as_slice()) {
                path.pop();
                continue;
            }
            if !through.contains(path.as_slice())
                || self.conc_uncovered_in(&s.base, given, through, path)
            {
                return true;
            }
            path.pop();
        }
        false
    }

    /// Type the formal part of an individual association or conversion,
    /// in which the name of the formal `root` denotes the formal as an
    /// object of its declared type. None, with nothing typed, when that
    /// type depends on a generic of the instance, and when the part's type
    /// is not known.
    fn conc_formal_part(
        &mut self,
        root: ExprId,
        part: ExprId,
        f: &Iface,
        actuals: &Actuals,
        want: &Want,
    ) -> Option<Ty> {
        let DeclTy::Object(s) = ty::decl_type(self.db, self.project, &f.key) else {
            return None;
        };
        if actuals.ty(&s.base).as_ref() != Some(&s.base) || self.unknown(&s.base) {
            return None;
        }
        let saved = self.res.insert(root, Res::Def(Def::Decl(f.key.clone())));
        let t = self.check(part, want);
        match saved {
            Some(r) => self.res.insert(root, r),
            None => self.res.remove(&root),
        };
        t.filter(|t| !self.unknown(t))
    }

    /// The subtype of an interface object, as seen from the instance; None
    /// when it is not known here.
    fn conc_formal_subtype(&mut self, f: &Iface, actuals: &Actuals) -> Option<ty::Subtype> {
        if let Some(s) = self.conc_instance_subtype(f, actuals) {
            return Some(s);
        }
        let DeclTy::Object(mut s) = ty::decl_type(self.db, self.project, &f.key) else {
            return None;
        };
        s.base = actuals.ty(&s.base)?;
        if self.unknown(&s.base) {
            return None;
        }
        Some(s)
    }

    /// The subtype the interface object `f` has in the instance: its
    /// declared one, or for one declared of a generic type of the instance
    /// or of a type of one of its generic packages, that subtype with the
    /// subtype each actual denotes, its constraint included, in place of the
    /// generic (LRM 6.5.3, 6.5.5, 6.5.7.2). None when an actual it needs is
    /// missing or denotes nothing.
    fn conc_instance_subtype(&mut self, f: &Iface, actuals: &Actuals) -> Option<ty::Subtype> {
        let DeclTy::Object(s) = ty::decl_type(self.db, self.project, &f.key) else {
            return None;
        };
        let s = if actuals.ty(&s.base).as_ref() == Some(&s.base) {
            s
        } else {
            let map = actuals.map.clone();
            match ty::mapped_type(self.db, self.project, map, &f.key) {
                DeclTy::Object(m) if actuals.ty(&m.base).as_ref() == Some(&m.base) => m,
                _ => return None,
            }
        };
        (!self.unknown(&s.base)).then_some(s)
    }

    /// An aggregate associated in whole with the generic or port `f`:
    /// with others it needs a formal of a fully constrained array subtype
    /// in the instance (LRM 9.3.3.3 a, 6.5.7.2).
    fn conc_whole_aggregate(&mut self, f: &Iface, actuals: &Actuals, x: ExprId) {
        if let Some(s) = self.conc_instance_subtype(f, actuals) {
            self.map_aggregate(&s, x);
        }
    }

    /// An aggregate associated with the part `fx` of the generic or port `f`,
    /// which is typed: with others it needs a member of a fully constrained
    /// array subtype in the instance, or a slice (LRM 9.3.3.3 a).
    fn conc_member_aggregate(&mut self, f: &Iface, actuals: &Actuals, fx: ExprId, x: ExprId) {
        if !self.is_aggregate(x) {
            return;
        }
        let Some(mut s) = self.conc_instance_subtype(f, actuals) else {
            return;
        };
        let mut links = Vec::new();
        let mut e = fx;
        while let Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. } = self.src.expr(e) {
            links.push(e);
            e = *prefix;
        }
        let mut slice = false;
        for l in links.into_iter().rev() {
            let Fact::Typed(t) = self.fact(l) else {
                return;
            };
            let of_key = &mut |k: &DeclKey| ty::decl_type(self.db, self.project, k);
            let part = match &t.via {
                Via::Element(n) => ty::field_subtype(&s, n, of_key),
                Via::Index => ty::element_subtype(&s, of_key),
                Via::Slice => Some(s),
                _ => None,
            };
            slice = matches!(t.via, Via::Slice);
            let Some(part) = part else {
                return;
            };
            s = part;
        }
        if !slice {
            self.map_aggregate(&s, x);
        }
    }

    // Generic maps.

    fn conc_generic_map(
        &mut self,
        formals: &[Iface],
        map: Option<&[Assoc]>,
        owner: Owner,
        actuals: &mut Actuals,
    ) {
        let list = map.unwrap_or(&[]);
        let Associations {
            mut slots,
            faulty,
            bad,
            later,
        } = self.conc_associate(formals, list, ListKind::Generic);
        for f in formals {
            match f.kind {
                DeclKind::InterfaceType => {
                    if let DeclTy::Type(d) = ty::decl_type(self.db, self.project, &f.key) {
                        actuals.types.push((d.ty, None));
                    }
                }
                DeclKind::InterfacePackage { .. } => actuals.packages.push(f.key.clone()),
                _ => {}
            }
        }
        // The actuals of generic types first: the types of the other
        // formals depend on them.
        let mut work = Vec::new();
        for (i, f) in formals.iter().enumerate() {
            for s in &slots[i] {
                let a = &list[s.assoc];
                if let Actual::Inertial(x) = a.actual {
                    self.conc_issue(
                        code::ASSOCIATION_FORM,
                        x,
                        "inertial may appear only in a port map (LRM 6.5.7.1)".into(),
                    );
                    self.defer_tree(x, Deferral::Context);
                    continue;
                }
                let Actual::Expr(x) = a.actual else { continue };
                if f.kind == DeclKind::InterfaceType {
                    if matches!(s.part, Part::Whole) {
                        self.conc_type_actual(f, x, actuals);
                    } else {
                        self.defer_tree(x, Deferral::Context);
                    }
                    continue;
                }
                work.push((i, s.clone(), x));
            }
        }
        for (i, s, x) in work {
            let f = &formals[i];
            let a = &list[s.assoc];
            if s.conversion {
                let n = f.name();
                self.conc_issue(
                    code::ASSOCIATION_FORM,
                    a.formal.unwrap_or(x),
                    format!(
                        "generic {n} is of mode in: a formal part may convert only a formal of mode out, inout, buffer or linkage (LRM 6.5.7.1)"
                    ),
                );
                self.defer_tree(x, Deferral::Context);
                continue;
            }
            match (&f.kind, &s.part) {
                (DeclKind::InterfaceObject { .. }, Part::Whole) => {
                    match self.conc_formal_subtype(f, actuals) {
                        Some(t) => {
                            self.check(x, &Want::Ty(t.base));
                            self.conc_whole_aggregate(f, actuals, x);
                        }
                        None => self.defer_tree(x, Deferral::Generic),
                    }
                }
                (DeclKind::InterfaceObject { .. }, Part::Member { .. }) => {
                    let (Some(root), Some(fx)) = (s.root, a.formal) else {
                        continue;
                    };
                    match self.conc_formal_part(root, fx, f, actuals, &Want::Unknown) {
                        Some(t) => {
                            self.check(x, &Want::Ty(t));
                            self.conc_member_aggregate(f, actuals, fx, x);
                        }
                        None => self.defer_tree(x, Deferral::Generic),
                    }
                }
                (DeclKind::InterfaceSubprogram { .. }, Part::Whole) => {
                    self.conc_subprogram_actual(f, x, owner, actuals)
                }
                (DeclKind::InterfacePackage { .. }, Part::Whole) => {
                    let formal = ty::Formal {
                        key: f.key.clone(),
                        kind: f.kind.clone(),
                    };
                    let at = ty::Associating::Map(actuals.map.clone());
                    self.package_actual(at, &formal, x);
                    if let Some(Res::Def(def)) = self.res.get(&x).cloned()
                        && let Some(c) = crate::resolve::container_of(self.db, self.project, &def)
                    {
                        Arc::make_mut(&mut actuals.map)
                            .actuals
                            .push((f.key.clone(), ty::Actual::Package(c)));
                    }
                }
                _ => self.defer_tree(x, Deferral::Context),
            }
        }
        // The associations that did not tell their formal, with the generics
        // of its designator.
        let mut untold: Vec<(Vec<usize>, Vec<Untold>)> = Vec::new();
        for (assoc, same) in later {
            let mut leave = |options| {
                let u = Untold { assoc, options };
                match untold.iter_mut().find(|(s, _)| *s == same) {
                    Some((_, list)) => list.push(u),
                    None => untold.push((same.clone(), vec![u])),
                }
            };
            let x = match list[assoc].actual {
                Actual::Expr(x) => x,
                Actual::Inertial(x) => {
                    leave(same.clone());
                    self.conc_issue(
                        code::ASSOCIATION_FORM,
                        x,
                        "inertial may appear only in a port map (LRM 6.5.7.1)".into(),
                    );
                    self.defer_tree(x, Deferral::Context);
                    continue;
                }
                Actual::Open => {
                    leave(Vec::new());
                    continue;
                }
                Actual::Box | Actual::Default => {
                    leave(same.clone());
                    continue;
                }
            };
            let first = &formals[same[0]];
            let profiles =
                same.iter().map(
                    |&j| match ty::decl_type(self.db, self.project, &formals[j].key) {
                        DeclTy::Subprogram(p) => actuals.profile(&p),
                        _ => None,
                    },
                );
            let profiles: Vec<_> = profiles.collect();
            let formal = ty::Formal {
                key: first.key.clone(),
                kind: first.kind.clone(),
            };
            let i = match self.overloaded_formal(&formal, &profiles, x) {
                Ok(j) => same[j],
                Err(fitting) => {
                    leave(fitting.into_iter().map(|j| same[j]).collect());
                    self.defer_tree(x, Deferral::Context);
                    continue;
                }
            };
            if !slots[i].is_empty() {
                let n = first.name();
                self.conc_issue(
                    code::ASSOCIATION,
                    list[assoc].formal.unwrap_or(x),
                    format!("generic {n} is associated more than once (LRM 6.5.7.2)"),
                );
                continue;
            }
            slots[i].push(Slot {
                assoc,
                part: Part::Whole,
                conversion: false,
                root: None,
            });
            self.conc_subprogram_actual(&formals[i], x, owner, actuals);
        }
        let mut judged = vec![false; formals.len()];
        for (same, associations) in &untold {
            let free: Vec<usize> = same
                .iter()
                .copied()
                .filter(|&f| slots[f].is_empty())
                .collect();
            let mut required = Vec::new();
            // Where all are open, none of these has an actual.
            let told = associations.iter().all(|u| u.options.is_empty());
            for &f in free.iter().filter(|_| !told) {
                judged[f] = true;
                let needs = match subprogram_default(&formals[f].kind) {
                    SubprogramDefault::None => !faulty,
                    SubprogramDefault::Name => false,
                    SubprogramDefault::Box => {
                        match ty::decl_type(self.db, self.project, &formals[f].key) {
                            DeclTy::Subprogram(p) => actuals
                                .profile(&p)
                                .is_some_and(|p| !self.box_fits(&p, formals[f].name())),
                            _ => false,
                        }
                    }
                };
                if needs {
                    required.push(f);
                }
            }
            let (extra, lacking) = settle(&free, &required, associations);
            for i in extra {
                if let Some(at) = list[i].formal {
                    let n = formals[same[0]].name();
                    self.conc_issue(
                        code::ASSOCIATION,
                        at,
                        format!("generic {n} is associated more than once (LRM 6.5.7.2)"),
                    );
                }
            }
            for f in lacking {
                let formal = &formals[f];
                if matches!(subprogram_default(&formal.kind), SubprogramDefault::Box) {
                    if let Some(at) = self.conc_anchor(map, None, owner) {
                        self.conc_box_default(formal, at, owner, actuals);
                    }
                    continue;
                }
                let n = formal.name();
                let message = format!("generic {n} has no actual and no default (LRM 6.5.6.2)");
                self.conc_missing(code::MISSING_ACTUAL, map, None, owner, formal, message);
            }
        }
        // Formals without an actual, or with `open` (LRM 6.5.6.2).
        for (i, f) in formals.iter().enumerate() {
            if judged[i] {
                continue;
            }
            let n = f.name().clone();
            let open = slots[i]
                .iter()
                .find(|s| matches!(list[s.assoc].actual, Actual::Open));
            if let Some(s) = open
                && matches!(s.part, Part::Member { .. })
                && let Some(at) = list[s.assoc].formal
            {
                self.conc_issue(
                    code::ASSOCIATION_FORM,
                    at,
                    format!("generic {n} is associated individually, so none of its associations may be open (LRM 6.5.7.1)"),
                );
                continue;
            }
            if slots[i]
                .iter()
                .any(|s| matches!(s.part, Part::Member { .. }))
            {
                if !faulty
                    && !bad[i]
                    && let Some(t) = self.conc_formal_subtype(f, actuals)
                    && let Some(e) = self.conc_uncovered(&t.base, &slots[i])
                {
                    let message = format!(
                        "element {e} of generic {n} is not associated: every element of a formal associated individually needs an actual (LRM 6.5.7.1, 6.5.6.2)"
                    );
                    self.conc_missing(
                        code::MISSING_ACTUAL,
                        map,
                        slots[i].first(),
                        owner,
                        f,
                        message,
                    );
                }
                continue;
            }
            if !slots[i].is_empty() && open.is_none() {
                continue;
            }
            let missing = match &f.kind {
                DeclKind::InterfaceObject { default, .. } => !default,
                DeclKind::InterfaceType | DeclKind::InterfacePackage { .. } => true,
                DeclKind::InterfaceSubprogram { default, .. } => match default {
                    SubprogramDefault::None => true,
                    SubprogramDefault::Name => false,
                    SubprogramDefault::Box => {
                        if let Some(at) = self.conc_anchor(map, open, owner) {
                            self.conc_box_default(f, at, owner, actuals);
                        }
                        false
                    }
                },
                _ => false,
            };
            // A formal named wrongly may have been meant for this one.
            if missing && !faulty {
                self.conc_missing(
                    code::MISSING_ACTUAL,
                    map,
                    open,
                    owner,
                    f,
                    format!("generic {n} has no actual and no default (LRM 6.5.6.2)"),
                );
            }
        }
    }

    /// The actual of a generic subprogram: a subprogram of a profile
    /// conforming to the formal's, with the generic types of the instance
    /// replaced by their actuals (LRM 6.5.7.2, 4.10).
    fn conc_subprogram_actual(&mut self, f: &Iface, x: ExprId, owner: Owner, actuals: &Actuals) {
        let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, &f.key) else {
            return;
        };
        let Some(p) = actuals.profile(&p) else {
            return;
        };
        if self.profile_unknown(&p) {
            return;
        }
        // A predefined attribute that denotes a function may be the
        // actual (LRM 6.5.7.2); its profile is the attribute slice's.
        if matches!(self.src.expr(x), Expr::Attribute { .. }) {
            self.defer_tree(x, Deferral::Attribute);
            return;
        }
        let Some((candidates, shown)) = self.named_subprograms(x) else {
            return;
        };
        let formal = ty::Formal {
            key: f.key.clone(),
            kind: f.kind.clone(),
        };
        let chosen = self.choose(x, &p, &candidates, &shown, &formal, false);
        self.conc_chosen(owner, f, chosen);
    }

    /// Keep the subprogram the generic subprogram `f` of the map of `owner`
    /// denotes.
    fn conc_chosen(&mut self, owner: Owner, f: &Iface, chosen: Option<ty::Overload>) {
        let at = match owner {
            Owner::Instance(name) => Some(name),
            Owner::Block => None,
        };
        if let Some(o) = chosen {
            self.out
                .map_subprograms
                .push((at, f.key.uninstantiated(), o));
        }
    }

    /// An unassociated generic subprogram with `is <>`: the subprogram of
    /// its designator with a conforming profile directly visible at the
    /// instance (LRM 6.5.6.2).
    fn conc_box_default(&mut self, f: &Iface, at: ExprId, owner: Owner, actuals: &Actuals) {
        let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, &f.key) else {
            return;
        };
        let Some(p) = actuals.profile(&p) else {
            return;
        };
        if self.profile_unknown(&p) {
            return;
        }
        let candidates = self.visible(f.name());
        let shown = f.name().to_string();
        let formal = ty::Formal {
            key: f.key.clone(),
            kind: f.kind.clone(),
        };
        let before = self.out.issues.len();
        let chosen = self.choose(at, &p, &candidates, &shown, &formal, true);
        if let Some(i) = self.out.issues.get(before) {
            let missing = (f.key.uninstantiated(), i.code, i.message.clone());
            self.out.missing.push(missing);
        }
        self.conc_chosen(owner, f, chosen);
    }

    // Port maps.

    fn conc_port_map(
        &mut self,
        formals: &[Iface],
        map: Option<&[Assoc]>,
        owner: Owner,
        actuals: &Actuals,
    ) {
        let list = map.unwrap_or(&[]);
        let Associations {
            slots, faulty, bad, ..
        } = self.conc_associate(formals, list, ListKind::Port);
        for (i, f) in formals.iter().enumerate() {
            let DeclKind::InterfaceObject { mode, .. } = f.kind else {
                continue;
            };
            let subtype = self.conc_formal_subtype(f, actuals);
            for s in &slots[i] {
                let a = &list[s.assoc];
                self.conc_port_association(f, mode, subtype.as_ref(), actuals, a, s);
            }
        }
        // Formals without an actual, or with `open` (LRM 6.5.6.3).
        for (i, f) in formals.iter().enumerate() {
            let DeclKind::InterfaceObject { mode, default, .. } = f.kind else {
                continue;
            };
            let n = f.name().clone();
            let open = slots[i]
                .iter()
                .find(|s| matches!(list[s.assoc].actual, Actual::Open));
            if slots[i]
                .iter()
                .any(|s| matches!(s.part, Part::Member { .. }))
            {
                if let Some(s) = open
                    && let Some(at) = list[s.assoc].formal
                {
                    self.conc_issue(
                        code::ASSOCIATION_FORM,
                        at,
                        format!("port {n} is associated individually, so none of its associations may be open (LRM 6.5.7.1)"),
                    );
                    continue;
                }
                if !faulty
                    && !bad[i]
                    && let Some(t) = self.conc_formal_subtype(f, actuals)
                    && let Some(e) = self.conc_uncovered(&t.base, &slots[i])
                {
                    let message = format!(
                        "element {e} of port {n} is not associated: every element of a formal associated individually needs an actual (LRM 6.5.7.1, 6.5.6.3)"
                    );
                    self.conc_missing(code::MISSING_PORT, map, slots[i].first(), owner, f, message);
                }
                continue;
            }
            if !slots[i].is_empty() && open.is_none() {
                continue;
            }
            if faulty {
                continue;
            }
            let how = if open.is_some() {
                "is open"
            } else {
                "has no actual"
            };
            if mode == Mode::In {
                if !default {
                    self.conc_missing(
                        code::MISSING_PORT,
                        map,
                        open,
                        owner,
                        f,
                        format!("port {n} of mode in {how}, and it has no default (LRM 6.5.6.3)"),
                    );
                }
                continue;
            }
            let Some(t) = self.conc_instance_subtype(f, actuals) else {
                continue;
            };
            if matches!(self.class(&t.base), Some(Class::Array | Class::Record))
                && self.fully_constrained(&t, 0) == Some(false)
            {
                self.conc_missing(
                    code::MISSING_PORT,
                    map,
                    open,
                    owner,
                    f,
                    format!(
                        "port {n} of mode {} {how}, and its subtype is not fully constrained (LRM 6.5.6.3)",
                        mode_word(mode)
                    ),
                );
            }
        }
    }

    /// One association of a formal port: the types of its formal and
    /// actual parts, and the form of its actual.
    fn conc_port_association(
        &mut self,
        f: &Iface,
        mode: Mode,
        subtype: Option<&ty::Subtype>,
        actuals: &Actuals,
        a: &Assoc,
        s: &Slot,
    ) {
        let n = f.name().clone();
        let fx = a.formal;
        if s.conversion
            && mode == Mode::In
            && let Some(fx) = fx
        {
            self.conc_issue(
                code::ASSOCIATION_FORM,
                fx,
                format!(
                    "port {n} is of mode in: a formal part may convert only a formal of mode out, inout, buffer or linkage (LRM 6.5.7.1)"
                ),
            );
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                self.defer_tree(x, Deferral::Context);
            }
            return;
        }
        let (x, inertial) = match a.actual {
            Actual::Expr(x) => (x, false),
            Actual::Inertial(x) => (x, true),
            _ => {
                if s.conversion
                    && let Some(fx) = fx
                {
                    self.conc_issue(
                        code::ASSOCIATION_FORM,
                        fx,
                        format!("the formal part of port {n} converts it, so its actual cannot be open (LRM 6.5.7.1)"),
                    );
                }
                return;
            }
        };
        let Some(subtype) = subtype else {
            self.defer_tree(x, Deferral::Generic);
            return;
        };
        match (s.conversion, &s.part, s.root, fx) {
            (false, Part::Whole, _, _) => {
                self.check(x, &Want::Ty(subtype.base.clone()));
                self.conc_driven(&n, mode, x, &subtype.base);
                self.conc_whole_aggregate(f, actuals, x);
            }
            (false, Part::Member { .. }, Some(root), Some(fx)) => {
                match self.conc_formal_part(root, fx, f, actuals, &Want::Unknown) {
                    Some(t) => {
                        self.check(x, &Want::Ty(t.clone()));
                        self.conc_driven(&n, mode, x, &t);
                        self.conc_member_aggregate(f, actuals, fx, x);
                    }
                    None => {
                        self.defer_tree(x, Deferral::Context);
                        return;
                    }
                }
            }
            // The formal part's conversion gives the type of the actual
            // designator; a conversion in the actual part gives the type of
            // the formal (LRM 6.5.7.1).
            (true, _, Some(root), Some(fx)) => match self.check(x, &Want::Unknown) {
                Some(t) if !self.unknown(&t) => {
                    let d = self.conc_designator(x, mode);
                    // What such a port reads is of its type, with or without
                    // a conversion in the actual part.
                    let reads = d != x || matches!(mode, Mode::Inout | Mode::Linkage);
                    // What the actual part converts to is of the type of the
                    // part of the port that the formal part names.
                    let of = match (&s.part, self.src.expr(fx)) {
                        (Part::Member { .. }, Expr::Apply { args, .. }) if reads => {
                            match args.first().and_then(actual_of) {
                                Some(p) => {
                                    self.conc_formal_part(root, p, f, actuals, &Want::Unknown)
                                }
                                None => None,
                            }
                        }
                        _ => Some(subtype.base.clone()),
                    };
                    let Some(of) = of else {
                        self.defer_tree(fx, Deferral::Context);
                        return;
                    };
                    let want = if reads && !self.unknown(&of) && t != of {
                        let why = match d == x {
                            true => format!(
                                ": port {n} of mode {} reads its actual, and the actual part has no conversion (LRM 6.5.7.1)",
                                mode_word(mode)
                            ),
                            false => String::new(),
                        };
                        self.conc_mismatch(x, &t, &of, &why);
                        self.set_fact(fx, Fact::Error);
                        return;
                    } else if d == x {
                        Some(t)
                    } else {
                        self.fact_type(d).filter(|t| !self.unknown(t))
                    };
                    match want {
                        Some(w) => {
                            self.conc_formal_part(root, fx, f, actuals, &Want::Ty(w));
                            if self.conc_parameters(fx).is_some_and(|c| c != 1) {
                                self.conc_issue(
                                    code::ASSOCIATION_FORM,
                                    fx,
                                    format!("the formal part of port {n} calls a function with more than one parameter: a conversion function has a single one (LRM 6.5.7.1)"),
                                );
                            }
                        }
                        None => {
                            self.defer_tree(fx, Deferral::Context);
                            return;
                        }
                    }
                }
                _ => {
                    self.defer_tree(fx, Deferral::Context);
                    return;
                }
            },
            _ => return,
        }
        if !matches!(self.fact(x), Fact::Typed(_)) {
            return;
        }
        self.conc_port_actual(&n, mode, x, inertial);
    }

    /// A port that also drives its actual, without a conversion in the formal
    /// part, has the type `of` of the object that the actual part `x` converts
    /// (LRM 6.5.7.1).
    fn conc_driven(&mut self, n: &Name, mode: Mode, x: ExprId, of: &Ty) {
        if !matches!(mode, Mode::Inout | Mode::Linkage) || self.unknown(of) {
            return;
        }
        let d = self.conc_designator(x, mode);
        if d == x {
            return;
        }
        if let Some(t) = self.fact_type(d)
            && !self.unknown(&t)
            && t != *of
        {
            let why = format!(
                ": port {n} of mode {} drives its actual, and the formal part has no conversion (LRM 6.5.7.1)",
                mode_word(mode)
            );
            self.conc_mismatch(d, &t, of, &why);
            self.set_fact(x, Fact::Error);
        }
    }

    /// Report that `x` has the type `found` and not `wanted`, and why.
    fn conc_mismatch(&mut self, x: ExprId, found: &Ty, wanted: &Ty, why: &str) {
        let set = self.of(found);
        let related = self.type_sites(Some(wanted), &set);
        let (found, wanted) = (self.ty_name(found), self.ty_name(wanted));
        self.issue_with(
            code::MISMATCH,
            x,
            format!("expression of type {found} where type {wanted} is required{why}"),
            related,
        );
    }

    /// How many parameters the function has that the call `x` calls, if it is
    /// one of a declared function.
    fn conc_parameters(&self, x: ExprId) -> Option<usize> {
        let Fact::Typed(t) = self.fact(x) else {
            return None;
        };
        let Via::Overload(ty::Overload::Decl(k)) = &t.via else {
            return None;
        };
        match ty::decl_type(self.db, self.project, k) {
            DeclTy::Subprogram(p) => Some(p.params.len()),
            _ => None,
        }
    }

    /// The actual designator of an actual part: the operand of a
    /// conversion function or type conversion applied to a signal or
    /// variable name for a formal of mode in, inout or linkage (LRM
    /// 6.5.7.1), else the whole actual part.
    fn conc_designator(&mut self, x: ExprId, mode: Mode) -> ExprId {
        if !matches!(mode, Mode::In | Mode::Inout | Mode::Linkage) {
            return x;
        }
        let Expr::Apply { args, .. } = self.src.expr(x).clone() else {
            return x;
        };
        let [a] = args.as_slice() else { return x };
        let (Actual::Expr(operand), None) = (&a.actual, a.formal) else {
            return x;
        };
        let converts = match self.fact(x) {
            Fact::Typed(t) => {
                matches!(t.via, Via::Conversion) || self.conc_parameters(x) == Some(1)
            }
            _ => false,
        };
        if !converts {
            return x;
        }
        match self.denotes(*operand) {
            Denotes::Object(o) if matches!(o.class, ObjClass::Signal | ObjClass::Variable) => {
                *operand
            }
            _ => x,
        }
    }

    /// The form of the actual of a formal port of mode `mode` (LRM
    /// 6.5.6.3, 6.5.7.3): an expression only for mode in, otherwise a
    /// static signal name, and a port only of a mode the formal's admits.
    fn conc_port_actual(&mut self, n: &Name, mode: Mode, x: ExprId, inertial: bool) {
        let m = mode_word(mode);
        if inertial {
            if mode != Mode::In {
                self.conc_issue(
                    code::PORT_ACTUAL,
                    x,
                    format!("port {n} is of mode {m}: only a port of mode in can be associated with an expression, inertial or not (LRM 6.5.6.3)"),
                );
            }
            return;
        }
        let d = self.conc_designator(x, mode);
        let denotes = self.denotes(d);
        if mode == Mode::In {
            // (a): a port of mode in takes a port of any mode but linkage.
            if let Denotes::Object(o) = &denotes
                && o.origin == Origin::Port
                && o.mode == Some(Mode::Linkage)
            {
                let name = self.root_name(d);
                self.conc_issue(
                    code::PORT_MODE,
                    d,
                    format!("{name} is a port of mode linkage: it cannot be the actual of port {n} of mode in (LRM 6.5.6.3)"),
                );
            }
            return;
        }
        match denotes {
            Denotes::Unknown => {}
            Denotes::Object(o) if o.class == ObjClass::Signal => {
                if let Some(why) = self.not_static(d) {
                    let name = self.root_name(d);
                    self.conc_issue(
                        code::PORT_ACTUAL,
                        d,
                        format!("this name of signal {name} is not static, as {why}: the actual of port {n} of mode {m} must be a static signal name (LRM 6.5.6.3)"),
                    );
                    return;
                }
                if o.implicit_guard() {
                    let name = self.root_name(d);
                    self.conc_issue(
                        code::GUARD_SOURCE,
                        d,
                        format!("{name} is the implicit signal GUARD of a block, which has no source, so it cannot be the actual of port {n} of mode {m} (LRM 11.2, 6.4.2.3)"),
                    );
                    return;
                }
                // (b) to (d): formals of the modes out, inout and buffer
                // take ports of those three modes; (e) linkage takes any.
                if mode != Mode::Linkage
                    && o.origin == Origin::Port
                    && let Some(am @ (Mode::In | Mode::Linkage)) = o.mode
                {
                    let name = self.root_name(d);
                    self.conc_issue(
                        code::PORT_MODE,
                        d,
                        format!(
                            "{name} is a port of mode {}: it cannot be the actual of port {n} of mode {m} (LRM 6.5.6.3)",
                            mode_word(am)
                        ),
                    );
                }
            }
            Denotes::Object(o) => {
                let name = self.root_name(d);
                self.conc_issue(
                    code::PORT_ACTUAL,
                    d,
                    format!("{name} is {}: the actual of port {n} of mode {m} must be a signal (LRM 6.5.7.3, 6.5.6.3)", what(&o)),
                );
            }
            Denotes::Value | Denotes::Other | Denotes::Aggregate => {
                self.conc_issue(
                    code::PORT_ACTUAL,
                    d,
                    format!("port {n} is of mode {m}: only a port of mode in can be associated with an expression, so its actual must be a static signal name or open (LRM 6.5.6.3)"),
                );
            }
        }
    }

    /// The actuals of the port maps of an instance or block statement that
    /// are not read: those of formals of mode out or linkage, and of
    /// formals the rules report (LRM 6.5.2). Formal parts are never read.
    pub(super) fn conc_unread(&mut self, kind: &StmtKind) -> Vec<ExprId> {
        let (map, ports) = match kind {
            StmtKind::Instance {
                unit:
                    InstantiatedUnit::Component { name, .. } | InstantiatedUnit::Entity { name, .. },
                port_map: Some(map),
                ..
            } => match self.conc_interface_region(*name) {
                Some(lists) => (map, interfaces(self.db, &lists, ListKind::Port)),
                None => return map.iter().filter_map(actual_of).collect(),
            },
            StmtKind::Instance {
                port_map: Some(map),
                ..
            } => return map.iter().filter_map(actual_of).collect(),
            _ => return Vec::new(),
        };
        self.conc_unread_of(map, &ports)
    }

    /// The same for the port map of a block whose header is `region`.
    pub(super) fn conc_unread_block(
        &mut self,
        unit: Arena,
        region: RegionId,
        map: &[Assoc],
    ) -> Vec<ExprId> {
        let ports = interfaces(self.db, &Lists::of(unit, region), ListKind::Port);
        self.conc_unread_of(map, &ports)
    }

    fn conc_unread_of(&mut self, map: &[Assoc], ports: &[Iface]) -> Vec<ExprId> {
        let mut out = Vec::new();
        let index = formal_index(ports);
        for (i, a) in map.iter().enumerate() {
            let Some(x) = actual_of(a) else { continue };
            let f = match a.formal {
                None => ports.get(i),
                Some(fx) => self
                    .conc_named(fx)
                    .and_then(|named| match self.res.get(&named.root) {
                        Some(Res::Formal(Some(Def::Decl(k)))) => {
                            index.get(&k.uninstantiated()).map(|&i| &ports[i])
                        }
                        _ => None,
                    }),
            };
            let read = match f.map(|f| &f.kind) {
                Some(DeclKind::InterfaceObject { mode, .. }) => match mode {
                    // Association with a formal of mode linkage is the one
                    // reading a linkage object allows (LRM 6.5.2); naming
                    // the mode here states that, though the arm below would
                    // also skip a linkage port, the only actual whose read
                    // a map can report.
                    Mode::Out | Mode::Linkage => false,
                    // A linkage port as the actual of a port of another mode
                    // is reported by the mode rule.
                    _ => {
                        !matches!(self.denotes(x), Denotes::Object(o) if o.mode == Some(Mode::Linkage) && o.origin == Origin::Port)
                    }
                },
                _ => false,
            };
            if !read {
                out.push(x);
            }
        }
        out
    }

    // Concurrent signal assignments.

    /// The rules of a concurrent statement itself, beyond those of its
    /// equivalent process (LRM 11.6).
    pub(super) fn conc_statement(&mut self, id: StmtId, kind: &StmtKind) {
        let StmtKind::SignalAssign {
            target,
            guarded,
            value,
            ..
        } = kind
        else {
            return;
        };
        // No null waveform element in a concurrent signal assignment.
        for v in null_elements(&self.src, value) {
            self.conc_issue(
                code::CONCURRENT_NULL,
                v,
                "a null waveform element cannot appear in a concurrent signal assignment (LRM 11.6)"
                    .into(),
            );
        }
        if *guarded {
            self.conc_guard(id);
        }
        // Whether the target is guarded.
        let mut names = Vec::new();
        match self.src.expr(*target).clone() {
            Expr::Aggregate(list) => names.extend(list.iter().map(|el| el.value)),
            _ => names.push(*target),
        }
        let mut kinds = Vec::new();
        for n in names {
            match self.denotes(n) {
                Denotes::Object(o) if o.class == ObjClass::Signal => kinds.push((n, o.guarded)),
                _ => return,
            }
        }
        if kinds.iter().any(|k| k.1) && kinds.iter().any(|k| !k.1) {
            self.conc_issue(
                code::GUARDED_TARGET,
                *target,
                "the target names guarded and unguarded signals: it must be either a guarded or an unguarded target (LRM 11.6)".into(),
            );
            return;
        }
        if !*guarded && kinds.first().is_some_and(|k| k.1) {
            let name = self.root_name(kinds[0].0);
            self.conc_issue(
                code::GUARDED_TARGET,
                *target,
                format!("{name} is a guarded signal: only a guarded assignment can have a guarded target (LRM 11.6)"),
            );
        }
    }

    /// A guarded assignment needs a signal GUARD visible: the implicit
    /// signal of a block with a guard condition, or an explicitly declared
    /// signal of type BOOLEAN, or an alias of one (LRM 11.6). A statement
    /// label named GUARD is reported by name resolution.
    fn conc_guard(&mut self, id: StmtId) {
        let v = crate::resolve::resolve_name_query(
            self.db,
            self.project,
            self.place.0,
            self.place.1,
            Name::new("guard"),
        );
        let candidates = v.candidates();
        let boolean = self.lang_ty(Lang::Boolean);
        let mut found = false;
        for d in &candidates {
            let Def::Decl(k) = d else { continue };
            found = true;
            match super::stmt::kind_of(self.db, k) {
                Some(DeclKind::Guard) | Some(DeclKind::Label(_)) | None => return,
                _ => {}
            }
            match super::stmt::decl_denotes(self.db, self.project, k) {
                Denotes::Object(o) if o.class == ObjClass::Signal => {
                    let subtype = match ty::decl_type(self.db, self.project, k) {
                        DeclTy::Object(s) | DeclTy::Alias(ty::AliasTy::Object(s)) => s,
                        _ => return,
                    };
                    if subtype.base == boolean || self.unknown(&subtype.base) {
                        return;
                    }
                }
                Denotes::Unknown => return,
                _ => {}
            }
        }
        let message = if found {
            "GUARD here is not a signal of type BOOLEAN: a guarded assignment needs the GUARD signal of a guarded block or a BOOLEAN signal named GUARD (LRM 11.6)"
        } else {
            "no signal GUARD is visible: a guarded assignment needs the GUARD signal of a guarded block or a BOOLEAN signal named GUARD (LRM 11.6)"
        };
        self.stmt_issue(code::GUARD, id, message.into());
    }
}

fn actual_of(a: &Assoc) -> Option<ExprId> {
    match a.actual {
        Actual::Expr(x) | Actual::Inertial(x) => Some(x),
        _ => None,
    }
}

/// The null waveform elements of a waveform.
fn null_elements(src: &super::engine::Src, w: &Waveforms) -> Vec<ExprId> {
    let mut out = Vec::new();
    let mut one = |w: &Waveform| {
        if let Waveform::Elements(list) = w {
            out.extend(
                list.iter()
                    .map(|(v, _)| *v)
                    .filter(|v| matches!(src.expr(*v), Expr::Literal(Literal::Null))),
            );
        }
    };
    match w {
        Waveforms::Simple(x) => one(x),
        Waveforms::Conditional(list) => list.iter().for_each(|(x, _)| one(x)),
        Waveforms::Selected { alternatives, .. } => alternatives.iter().for_each(|(x, _)| one(x)),
    }
    out
}
