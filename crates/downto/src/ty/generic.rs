//! Generic substitution (LRM 1076-2008 4.4, 4.9, 6.5.3, 6.5.5, 6.5.7.2).
//!
//! An uninstantiated package or subprogram is typed once, with its generic
//! types as interface types of no class. An instance has the declarations
//! of its uninstantiated package or subprogram (LRM 4.4, 4.9); in it the
//! name of a generic type denotes the subtype given as its actual (LRM
//! 6.5.3) and the name of an interface package the instance given as its
//! actual (LRM 6.5.5).
//!
//! - [`instance_types`] reads those actuals from the generic map of a
//!   package instance, interface package or subprogram instance: one query
//!   per instance, which reads the instantiation's own declarations and
//!   name resolution, never the uninstantiated unit's bodies.
//! - [`seen_through`] rewrites the type of a declaration of an
//!   uninstantiated package as it is seen through an instance: every
//!   declaration of the package it mentions carries the instance, a generic
//!   type becomes its actual subtype and an interface package its actual
//!   instance. Each declaration is rewritten on demand, by the
//!   per-declaration query [`super::decl_type`], so an instance costs only
//!   the declarations its users name.
//!
//! The generic subprograms of an instance keep their declarations, with
//! substituted profiles: overload resolution needs their parameter and
//! result types only. Which subprogram an actual or an `is <>` default
//! denotes, and every check of a generic map, is expression typing's.
use super::arena::Typer;
use super::hiding::Entry;
use super::model::*;
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::hir::{self, Actual as HirActual, DeclData, DeclId, DeclKind, ExprId, ItemTree};
use crate::hir::{EntryKind, ListKind, Owner, RegionData, RegionId};
use crate::index::UnitKind;
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, RegionSeg, Res};
use std::rc::Rc;
use std::sync::Arc;

/// What a generic map gives a generic type or a generic package.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Actual {
    /// The subtype denoted by the actual of a generic type (LRM 6.5.3).
    Type(Box<Subtype>),
    /// The instance denoted by the actual of a generic package (LRM 6.5.5).
    Package(Container),
}

/// The uninstantiated package or subprogram an instantiation names.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Uninstantiated {
    Package(Container),
    Subprogram(DeclKey),
}

/// One generic of an uninstantiated package or subprogram.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Formal {
    pub key: DeclKey,
    pub kind: DeclKind,
}

/// The generics of an instantiation and the actuals of its generic types
/// and generic packages.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct InstanceTypes {
    /// The uninstantiated package or subprogram, when its name resolves to
    /// one. None for an interface package that leads back to itself.
    pub of: Option<Uninstantiated>,
    /// Whether the name denotes something that is not uninstantiated: an
    /// ordinary or generic-mapped package or subprogram, an instance, or for
    /// a subprogram anything else (LRM 4.2.1, 4.7). `of` is it if it has no
    /// generics, and None otherwise: those of a generic-mapped one have their
    /// actuals, and the instance would give them others.
    pub(crate) ordinary: bool,
    /// Its generics in order, by their keys in the uninstantiated unit.
    pub formals: Vec<Formal>,
    /// The actuals, by the key of the generic in the uninstantiated unit.
    /// A generic type whose actual is missing or denotes no subtype has
    /// none: through the instance it stays an interface type of unknown
    /// class.
    pub actuals: Vec<(DeclKey, Actual)>,
    /// Whether a package instance or interface package is held by the
    /// instances of its own package again, which is an error.
    pub(crate) leads_back: bool,
}

impl InstanceTypes {
    pub fn actual(&self, generic: &DeclKey) -> Option<&Actual> {
        self.actuals
            .iter()
            .find(|(k, _)| k == generic)
            .map(|(_, a)| a)
    }
}

/// The actuals of an instantiation: a package instance unit, or a package
/// instance, interface package or subprogram instance declaration. A
/// declaration of an uninstantiated package seen through an instance has
/// the actuals written in the package, seen through that instance.
pub fn instance_types(db: &dyn Db, project: Project, site: Container) -> Arc<InstanceTypes> {
    instance_types_query(db, project, site)
}

#[salsa::tracked(returns(clone), cycle_result = instance_types_cycle)]
pub fn instance_types_query(db: &dyn Db, project: Project, site: Container) -> Arc<InstanceTypes> {
    db.note_execution("instance_types");
    if let Container::Decl(k) = &site
        && k.instance.is_some()
    {
        let inner = instance_types(db, project, Container::Decl(k.uninstantiated()));
        let Some(s) = Subst::through(db, project, k) else {
            return inner;
        };
        let mut out = (*inner).clone();
        s.instance_types(&mut out);
        return Arc::new(out);
    }
    let arena = match &site {
        Container::Unit(u) => Arena::Unit(*u),
        Container::Decl(k) => k.arena,
    };
    let mut t = Typer::open(db, project, arena);
    Arc::new(actuals_of(&mut t, &site).unwrap_or_default())
}

fn instance_types_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _site: Container,
) -> Arc<InstanceTypes> {
    Arc::default()
}

/// What an instantiation instantiates: a package or subprogram named in it,
/// or, for a package or subprogram whose header carries a generic clause
/// together with a generic map, the declaration itself (LRM 4.2.1, 4.7).
enum Target {
    Named {
        name: ExprId,
        signature: Option<hir::Signature>,
        subprogram: bool,
    },
    Itself(Uninstantiated),
}

/// The target and generic map of an instantiation in the arena `t` types.
fn instantiation(t: &Typer<'_>, site: &Container) -> Option<(Target, Vec<hir::Assoc>)> {
    match site {
        Container::Unit(u) => match t.region_data(ItemTree::ROOT) {
            RegionData::Instance {
                uninstantiated,
                generic_map,
            } if crate::resolve::unit_id(t.db(), *u).map(|i| i.kind)
                == Some(UnitKind::PackageInstance) =>
            {
                let target = Target::Named {
                    name: uninstantiated,
                    signature: None,
                    subprogram: false,
                };
                Some((target, generic_map.unwrap_or_default()))
            }
            RegionData::GenericMap(map) => {
                Some((Target::Itself(Uninstantiated::Package(site.clone())), map))
            }
            _ => None,
        },
        Container::Decl(k) => {
            let d = t.table().find(k)?;
            match (t.decl(d).kind.clone(), t.decl_data(d)) {
                (
                    DeclKind::PackageInstance | DeclKind::InterfacePackage { .. },
                    DeclData::Package {
                        uninstantiated: Some(u),
                        generic_map,
                    },
                ) => {
                    let target = Target::Named {
                        name: u,
                        signature: None,
                        subprogram: false,
                    };
                    Some((target, generic_map.unwrap_or_default()))
                }
                (
                    DeclKind::Package { .. },
                    DeclData::Package {
                        uninstantiated: None,
                        generic_map: Some(map),
                    },
                ) => Some((Target::Itself(Uninstantiated::Package(site.clone())), map)),
                (
                    DeclKind::Subprogram {
                        form: hir::SubprogramForm::Instance,
                        ..
                    },
                    DeclData::Subprogram {
                        uninstantiated: Some(u),
                        signature,
                        generic_map,
                        ..
                    },
                ) => {
                    let target = Target::Named {
                        name: u,
                        signature,
                        subprogram: true,
                    };
                    Some((target, generic_map.unwrap_or_default()))
                }
                (
                    DeclKind::Subprogram { .. },
                    DeclData::Subprogram {
                        uninstantiated: None,
                        generic_map: Some(map),
                        ..
                    },
                ) => Some((Target::Itself(Uninstantiated::Subprogram(k.clone())), map)),
                _ => None,
            }
        }
    }
}

/// The generics and the type and package actuals of an instantiation in
/// the arena `t` types.
pub(super) fn actuals_of(t: &mut Typer<'_>, site: &Container) -> Option<InstanceTypes> {
    let (target, map) = instantiation(t, site)?;
    // What it instantiates, and whether that can be instantiated.
    let (of, fits) = match target {
        Target::Itself(of) => (Some(of), true),
        Target::Named {
            name,
            signature,
            subprogram: true,
        } => {
            let (k, fits) = uninstantiated_subprogram(t, site, name, signature.as_ref())?;
            (k.map(Uninstantiated::Subprogram), fits)
        }
        Target::Named { name, .. } => {
            let Some(Res::Def(def)) = t.res_of(name).cloned() else {
                return None;
            };
            let c = crate::resolve::container_of(t.db(), t.project(), &def)?;
            let fits = crate::resolve::uninstantiated_package(t.db(), &c);
            (Some(Uninstantiated::Package(c)), fits)
        }
    };
    let of = match of {
        Some(of) if fits || generics(t.db(), &of).is_empty() => of,
        _ => {
            return Some(InstanceTypes {
                ordinary: true,
                ..InstanceTypes::default()
            });
        }
    };
    let back = leads_back(t.db(), t.project(), site, &of);
    let interface = matches!(site, Container::Decl(k)
        if matches!(super::shape::decl_kind(t.db(), k), Some(DeclKind::InterfacePackage { .. })));
    let followed = !(back && interface);
    // Without a generic map, one that is not followed has no use for them.
    let formals = if followed || !map.is_empty() {
        generics(t.db(), &of)
    } else {
        Vec::new()
    };
    let mut actuals: Vec<(DeclKey, Actual)> = Vec::new();
    for (i, a) in map.iter().enumerate() {
        let generic = match a.formal {
            Some(f) => match t.res_of(f) {
                Some(Res::Formal(Some(Def::Decl(k)))) => k.uninstantiated(),
                _ => continue,
            },
            None => match formals.get(i) {
                Some(f) => f.key.clone(),
                None => continue,
            },
        };
        let (Some(formal), HirActual::Expr(x)) =
            (formals.iter().find(|f| f.key == generic), &a.actual)
        else {
            continue;
        };
        if actuals.iter().any(|(k, _)| *k == generic) {
            continue;
        }
        match formal.kind {
            DeclKind::InterfaceType => {
                if let Ok(s) = t.type_actual(*x) {
                    actuals.push((generic, Actual::Type(Box::new(s))));
                }
            }
            DeclKind::InterfacePackage { .. } => {
                if let Some(Res::Def(def)) = t.res_of(*x).cloned()
                    && let Some(c) = crate::resolve::container_of(t.db(), t.project(), &def)
                {
                    actuals.push((generic, Actual::Package(c)));
                }
            }
            _ => {}
        }
    }
    Some(InstanceTypes {
        of: followed.then_some(of),
        ordinary: !fits,
        formals,
        actuals,
        leads_back: back,
    })
}

/// Whether the package instance or interface package `site`, whose name for
/// its uninstantiated package denotes `of`, is held by the instances of `of`
/// again: what it denotes would have no end. That is so when it is declared
/// in `of` (LRM 4.9, 6.5.5; DT0218, DT0211), when `of` or an instance it is
/// named through lies in another unit of a cycle of units (LRM 13.5;
/// DT0211), when an instance it is named through is one of these, and when it
/// does not end before the site, as one that such an instance leads to. In
/// every other text a package ends before a name of it, also one through an
/// instance, as that instance follows its package. So following the names
/// goes back in the text, and ends.
fn leads_back(db: &dyn Db, project: Project, site: &Container, of: &Uninstantiated) -> bool {
    let (Container::Decl(k), Uninstantiated::Package(p)) = (site, of) else {
        return false;
    };
    if !matches!(
        super::shape::decl_kind(db, k),
        Some(DeclKind::InterfacePackage { .. } | DeclKind::PackageInstance)
    ) {
        return false;
    }
    if !precedes(db, p, k) {
        return true;
    }
    let mut at = p;
    loop {
        let unit = match at {
            Container::Unit(u) => *u,
            Container::Decl(c) => c.arena.unit(),
        };
        if crate::resolve::mutual(db, project, k.arena.unit(), unit) {
            return true;
        }
        let Container::Decl(c) = at else { break };
        let Some(j) = &c.instance else { break };
        at = &j.container;
        if let Container::Decl(c) = at
            && instance_types(db, project, Container::Decl(c.uninstantiated())).leads_back
        {
            return true;
        }
    }
    // The package of another instance is not the one around the site.
    !matches!(p, Container::Decl(c) if c.instance.is_some())
        && super::shape::shape(db, project, site, of).is_some_and(|s| s.inside(k))
}

/// Whether the package `p` ends before the declaration `k` where one text
/// declares both, as it does for every name but one through an instance of a
/// package inside itself. The generics of `p` then stand before `k` too, so
/// following interface packages to those of what they name ends.
fn precedes(db: &dyn Db, p: &Container, k: &DeclKey) -> bool {
    let Container::Decl(p) = p else {
        return true;
    };
    if p.arena != k.arena {
        return true;
    }
    let within = k.region.strip_prefix(&*p.region).and_then(|r| r.first());
    if matches!(within, Some(RegionSeg::Decl(n, w)) if *n == p.name && *w == p.which) {
        return false;
    }
    let (file, ast, key) = super::arena::split(k.arena);
    let table = crate::resolve::table_query(db, file, ast, key);
    table.find(&p.uninstantiated()) < table.find(&k.uninstantiated())
}

/// What a subprogram instantiation names, and whether that is an
/// uninstantiated subprogram: the one candidate with a generic list and no
/// generic map, or the one its signature matches (LRM 4.4). Without one, the
/// first ordinary subprogram of the name, if it has any. None where several
/// are left, and for what name resolution reported.
fn uninstantiated_subprogram(
    t: &mut Typer<'_>,
    site: &Container,
    name: ExprId,
    signature: Option<&hir::Signature>,
) -> Option<(Option<DeclKey>, bool)> {
    let defs: Vec<Def> = match t.res_of(name).cloned() {
        Some(Res::Def(d)) => vec![d],
        Some(Res::Overloaded(ds)) => ds.to_vec(),
        _ => return None,
    };
    let defs = visible(t, site, name, defs);
    // An alias with a signature denotes the subprogram itself (LRM 6.6.3).
    let subprograms: Vec<DeclKey> = defs
        .into_iter()
        .map(|d| match d {
            Def::Decl(k) => {
                Def::Decl(aliased_subprogram(t.db(), &k, |k| t.type_of(k)).unwrap_or(k))
            }
            d => d,
        })
        .collect::<Vec<Def>>()
        .into_iter()
        .filter_map(|d| match d {
            Def::Decl(k)
                if matches!(
                    crate::resolve::decl_kind_query(
                        t.db(),
                        k.arena.unit().file,
                        k.uninstantiated()
                    ),
                    Some(DeclKind::Subprogram { .. })
                ) =>
            {
                Some(k)
            }
            _ => None,
        })
        .collect();
    let mut found: Vec<DeclKey> = subprograms
        .iter()
        .filter(|k| crate::resolve::is_uninstantiated_subprogram(t.db(), k))
        .cloned()
        .collect();
    // The same one named by several aliases is one subprogram.
    let mut met: FastSet<DeclKey> = FastSet::default();
    found.retain(|k| met.insert(k.clone()));
    if found.is_empty() {
        return Some((subprograms.into_iter().next(), false));
    }
    if let Some(sig) = signature
        && subprograms.len() > 1
    {
        let wanted = InstanceSignature::new(t, site, sig, &found);
        let mut fits = |k: &DeclKey| {
            let p = t.type_of(k);
            matches!(p, DeclTy::Subprogram(p) if wanted.as_ref()?.matches(&p.signature()))
                .then(|| k.clone())
        };
        let matched: Vec<DeclKey> = found.iter().filter_map(&mut fits).collect();
        if matched.is_empty()
            && let Some(k) = subprograms.iter().find_map(fits)
        {
            return Some((Some(k), false));
        }
        if found.len() > 1 {
            found = matched;
        }
    }
    match found.as_slice() {
        [one] => Some((Some(one.clone()), true)),
        _ => None,
    }
}

/// The declarations of `defs` that the simple name `name` in the
/// instantiation `site` denotes: those that no homograph hides there (LRM
/// 12.3, 12.4). All of them for another name.
fn visible(t: &mut Typer<'_>, site: &Container, name: ExprId, defs: Vec<Def>) -> Vec<Def> {
    let (hir::Expr::Name(n), Container::Decl(k), true) = (t.expr(name), site, defs.len() > 1)
    else {
        return defs;
    };
    let table = t.table();
    let Some(&(region, pos)) = table.find(k).and_then(|d| table.at.get(d.0 as usize)) else {
        return defs;
    };
    let scope = crate::resolve::ScopeId {
        arena: k.arena,
        region,
    };
    // Their types come from this typer, which may be typing them.
    let entries: Vec<Entry> = crate::resolve::candidates_at(t.db(), t.project(), scope, pos, &n)
        .into_iter()
        .filter_map(|c| match c.def {
            Def::Decl(k) => Some((t.type_of(&k), k, c.visibility)),
            _ => None,
        })
        .map(|(ty, k, visibility)| Entry {
            signature: match ty {
                DeclTy::Subprogram(p) | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => {
                    Some(p.signature())
                }
                DeclTy::Literal(t) => Some(Signature {
                    params: Vec::new(),
                    result: Some(t),
                }),
                _ => None,
            },
            overload: Overload::Decl(k),
            visibility,
            explicit: true,
        })
        .collect();
    let hiders = super::hiding::hiders(&entries);
    let hidden: FastSet<&DeclKey> = (entries.iter().zip(&hiders))
        .filter_map(|(e, by)| match &e.overload {
            Overload::Decl(k) if by.is_some() => Some(k),
            _ => None,
        })
        .collect();
    let kept = |d: &Def| !matches!(d, Def::Decl(k) if hidden.contains(k));
    defs.into_iter().filter(kept).collect()
}

/// What a type mark of the signature in a subprogram instantiation denotes.
enum InstanceMark {
    /// The formal generic types of its name: one of each uninstantiated
    /// subprogram that has one.
    Generic(Vec<DeclKey>),
    /// A base type.
    Type(Ty),
}

/// The signature in a subprogram instantiation. The formal generic types of
/// the uninstantiated subprograms that the name before it denotes are visible
/// by selection in it, and hide every other declaration of their names, for
/// the other subprograms of the name too (LRM 4.4, 12.3 r).
struct InstanceSignature {
    params: Vec<InstanceMark>,
    result: Option<InstanceMark>,
}

impl InstanceSignature {
    /// The signature `sig` of the instantiation `site`, whose name denotes the
    /// uninstantiated subprograms `named`. None where a mark is not known.
    fn new(
        t: &mut Typer<'_>,
        site: &Container,
        sig: &hir::Signature,
        named: &[DeclKey],
    ) -> Option<Self> {
        let mut types: FastMap<Name, Vec<DeclKey>> = FastMap::default();
        let named: Vec<Def> = named.iter().cloned().map(Def::Decl).collect();
        for k in generic_types(t.db(), t.project(), &named) {
            types.entry(k.name.clone()).or_default().push(k);
        }
        let place = match site {
            Container::Decl(k) => t.table().find(k),
            Container::Unit(_) => None,
        };
        let mut mark = |e: ExprId| {
            if let hir::Expr::Name(n) = t.expr(e) {
                if let Some(list) = types.get(&n) {
                    return Some(InstanceMark::Generic(list.clone()));
                }
                // Name resolution takes the generic types of subprograms that a
                // homograph hides too.
                if let Some(Res::Def(Def::Decl(k))) = t.res_of(e)
                    && is_generic_type(t.db(), k)
                {
                    return t.directly_visible_type(place?, e).map(InstanceMark::Type);
                }
            }
            t.signature_mark(e).ok().map(InstanceMark::Type)
        };
        Some(Self {
            params: sig.params.iter().map(|&e| mark(e)).collect::<Option<_>>()?,
            result: match sig.result {
                Some(e) => Some(mark(e)?),
                None => None,
            },
        })
    }

    /// Whether it matches the profile `p` (LRM 4.5.3).
    fn matches(&self, p: &Signature) -> bool {
        let same = |m: &InstanceMark, t: &Ty| match m {
            InstanceMark::Generic(list) => {
                matches!(t, Ty::Decl(k) if list.contains(&k.uninstantiated()))
            }
            InstanceMark::Type(m) => m == t,
        };
        self.params.len() == p.params.len()
            && self.params.iter().zip(&p.params).all(|(m, t)| same(m, t))
            && match (&self.result, &p.result) {
                (Some(m), Some(t)) => same(m, t),
                (None, None) => true,
                _ => false,
            }
    }
}

fn is_generic_type(db: &dyn Db, k: &DeclKey) -> bool {
    let kind = crate::resolve::decl_kind_query(db, k.arena.unit().file, k.uninstantiated());
    matches!(kind, Some(DeclKind::InterfaceType))
}

/// The formal generic types of the uninstantiated subprograms among `defs`,
/// which can be aliases.
pub(super) fn generic_types(db: &dyn Db, project: Project, defs: &[Def]) -> Vec<DeclKey> {
    let mut met: FastSet<DeclKey> = FastSet::default();
    let mut out = Vec::new();
    for d in defs {
        let Def::Decl(k) = d else { continue };
        let Some(k) = aliased_subprogram(db, k, |k| super::decl_type(db, project, k)) else {
            continue;
        };
        if !crate::resolve::is_uninstantiated_subprogram(db, &k) || !met.insert(k.clone()) {
            continue;
        }
        let list = generics(db, &Uninstantiated::Subprogram(k));
        let types = list
            .into_iter()
            .filter(|f| f.kind == DeclKind::InterfaceType);
        out.extend(types.map(|f| f.key));
    }
    out
}

/// The declared subprogram that the alias `k` denotes, if it is one of a
/// subprogram; `type_of` gives the type of a declaration.
fn aliased_subprogram(
    db: &dyn Db,
    k: &DeclKey,
    mut type_of: impl FnMut(&DeclKey) -> DeclTy,
) -> Option<DeclKey> {
    let mut seen: FastSet<DeclKey> = FastSet::default();
    let mut at = k.clone();
    // Through any number of aliases; one of itself is reported there.
    while matches!(
        crate::resolve::decl_kind_query(db, at.arena.unit().file, at.uninstantiated()),
        Some(DeclKind::Alias { .. })
    ) {
        if !seen.insert(at.clone()) {
            return None;
        }
        match type_of(&at) {
            DeclTy::Alias(AliasTy::Subprogram {
                target: Overload::Decl(target),
                ..
            }) => at = target,
            _ => return None,
        }
    }
    Some(at)
}

/// The actual subtype of the generic type `k` when it is declared by a
/// package or subprogram whose header also has a generic map: there the
/// generic type denotes its actual (LRM 4.7, 6.5.3).
pub(crate) fn mapped_actual(db: &dyn Db, project: Project, k: &DeclKey) -> Option<Subtype> {
    let (file, ast, key) = super::arena::split(k.arena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let d = table.find(k)?;
    let owner = |tree: &ItemTree| -> Option<Option<DeclId>> {
        let list = tree.region_of_decl(d);
        let r = tree.region(list).parent?;
        if !tree.has_generic_map(r) {
            return None;
        }
        Some(match tree.region(r).owner {
            Owner::Decl(o) => Some(o),
            _ => None,
        })
    };
    let owner = match k.arena {
        Arena::Unit(u) => owner(&hir::item_tree(db, u)),
        Arena::Body(b) => owner(&hir::body(db, b).locals),
    }?;
    let site = match (owner, k.arena) {
        (Some(o), _) => Container::Decl(table.key(o)?.clone()),
        (None, Arena::Unit(u)) => Container::Unit(u),
        (None, Arena::Body(_)) => return None,
    };
    match instance_types(db, project, site).actual(k) {
        Some(Actual::Type(s)) => Some((**s).clone()),
        _ => None,
    }
}

/// Whether the generic type `k` has no class where it is named: within an
/// entity, architecture, component or uninstantiated package or
/// subprogram that declares it. The generic type of a block statement, or
/// of a package or subprogram whose header has a generic map, denotes its
/// actual instead (LRM 6.5.3), and so does one seen through an instance.
pub fn classless_generic(db: &dyn Db, k: &DeclKey) -> bool {
    if k.instance.is_some() {
        return false;
    }
    let (file, ast, key) = super::arena::split(k.arena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let Some(d) = table.find(k) else {
        return false;
    };
    let classless = |tree: &ItemTree| {
        let list = tree.region_of_decl(d);
        match tree.region(list).parent {
            Some(r) => {
                !tree.has_generic_map(r) && !matches!(tree.region(r).owner, Owner::Block { .. })
            }
            None => true,
        }
    };
    match k.arena {
        Arena::Unit(u) => classless(&hir::item_tree(db, u)),
        Arena::Body(b) => classless(&hir::body(db, b).locals),
    }
}

/// The uninstantiated subprogram a subprogram instance copies, whose
/// parameter list, defaults included, the instance has (LRM 4.4). None for
/// any other declaration.
pub fn instantiated_subprogram(db: &dyn Db, project: Project, k: &DeclKey) -> Option<DeclKey> {
    let base = k.uninstantiated();
    let Some(DeclKind::Subprogram {
        form: hir::SubprogramForm::Instance,
        ..
    }) = crate::resolve::decl_kind_query(db, base.arena.unit().file, base.clone())
    else {
        return None;
    };
    match &instance_types(db, project, Container::Decl(base)).of {
        Some(Uninstantiated::Subprogram(u)) => Some(u.uninstantiated()),
        _ => None,
    }
}

/// The generics of an uninstantiated package or subprogram, in order.
pub fn generics(db: &dyn Db, of: &Uninstantiated) -> Vec<Formal> {
    let (arena, region) = match of {
        Uninstantiated::Package(Container::Unit(u)) => (Arena::Unit(*u), Some(ItemTree::ROOT)),
        Uninstantiated::Package(Container::Decl(k)) | Uninstantiated::Subprogram(k) => {
            let base = k.uninstantiated();
            let (file, ast, key) = super::arena::split(base.arena);
            let table = crate::resolve::table_query(db, file, ast, key);
            let Some(d) = table.find(&base) else {
                return Vec::new();
            };
            let region = match base.arena {
                Arena::Unit(u) => hir::item_tree(db, u).decl(d).region,
                Arena::Body(b) => hir::body(db, b).locals.decl(d).region,
            };
            (base.arena, region)
        }
    };
    let Some(region) = region else {
        return Vec::new();
    };
    let (file, ast, key) = super::arena::split(arena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let read = |tree: &ItemTree| generic_list(tree, region, |d| table.key(d).cloned());
    match arena {
        Arena::Unit(u) => read(&hir::item_tree(db, u)),
        Arena::Body(b) => read(&hir::body(db, b).locals),
    }
}

fn generic_list(
    tree: &ItemTree,
    region: RegionId,
    key: impl Fn(DeclId) -> Option<DeclKey>,
) -> Vec<Formal> {
    let Some(r) = tree.regions.get(region.0 as usize) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in &r.entries {
        let EntryKind::Interface(l) = e.kind else {
            continue;
        };
        if tree.region(l).owner != Owner::Interface(ListKind::Generic) {
            continue;
        }
        for x in &tree.region(l).entries {
            if let EntryKind::Decl(d) = x.kind
                && let Some(k) = key(d)
            {
                out.push(Formal {
                    key: k,
                    kind: tree.decl(d).kind.clone(),
                });
            }
        }
    }
    out
}

/// The profile of the subprogram instance `d` of the arena `t` types: the
/// profile of its uninstantiated subprogram with each generic type
/// replaced by its actual (LRM 4.4). Untyped when the uninstantiated
/// subprogram does not resolve or a generic type has no actual, which the
/// generic map's check reports.
pub(super) fn subprogram_instance(t: &mut Typer<'_>, d: DeclId) -> DeclTy {
    let Some(key) = t.table().key(d).cloned() else {
        return DeclTy::Untyped(Untyped::Missing);
    };
    let Some(types) = actuals_of(t, &Container::Decl(key)) else {
        return DeclTy::Untyped(Untyped::Unresolved);
    };
    let Some(Uninstantiated::Subprogram(target)) = types.of.clone() else {
        return DeclTy::Untyped(Untyped::Unresolved);
    };
    if types
        .formals
        .iter()
        .any(|f| f.kind == DeclKind::InterfaceType && types.actual(&f.key).is_none())
    {
        return DeclTy::Untyped(Untyped::Generic);
    }
    // The generics of the subprogram are substituted first, then those of
    // the package instance it is declared in, if any.
    let (db, project) = (t.db(), t.project());
    match t.type_of(&target.uninstantiated()) {
        DeclTy::Subprogram(p) => {
            let mut out = DeclTy::Subprogram(p);
            Subst::mapped(db, project, Arc::new(types)).decl_ty(&mut out);
            if target.instance.is_some() {
                seen_through(db, project, &mut out, &target);
            }
            out
        }
        DeclTy::Untyped(u) => DeclTy::Untyped(u),
        _ => DeclTy::Untyped(Untyped::Unresolved),
    }
}

/// The type of the generic `formal` of the instantiation `site` within the
/// instance: its subtype or profile with the actuals of the generic types
/// before it substituted.
pub fn formal_type(db: &dyn Db, project: Project, site: &Container, formal: &DeclKey) -> DeclTy {
    let types = instance_types(db, project, site.clone());
    match &types.of {
        Some(Uninstantiated::Package(target)) => {
            let depth = match target {
                Container::Unit(_) => 0,
                Container::Decl(k) => k.region.len() as u32 + 1,
            };
            let key = DeclKey {
                instance: Some(Arc::new(Instance::new(site.clone(), depth))),
                ..formal.uninstantiated()
            };
            super::decl_type(db, project, &key)
        }
        Some(Uninstantiated::Subprogram(target)) => {
            let target = target.clone();
            let mut t = mapped_type(db, project, types, &formal.uninstantiated());
            if target.instance.is_some() {
                seen_through(db, project, &mut t, &target);
            }
            t
        }
        None => DeclTy::Untyped(Untyped::Unresolved),
    }
}

/// Where the interface package a generic map associates is.
#[derive(Clone)]
pub enum Associating<'a> {
    /// In the generic map of a package or subprogram instantiation.
    Instance(&'a Container),
    /// In that of a design entity, component or block, with the actuals of
    /// the generics before it.
    Map(Arc<InstanceTypes>),
}

/// The uninstantiated package and the generic map of the interface package
/// `formal` with the actuals of the instantiation in place of the generics
/// they name (LRM 6.5.5, 6.5.7.2).
pub fn interface_package(
    db: &dyn Db,
    project: Project,
    at: Associating<'_>,
    formal: &DeclKey,
) -> Arc<InstanceTypes> {
    let substituted = |list: &[Option<Subst<'_>>]| {
        let inner = instance_types(db, project, Container::Decl(formal.clone()));
        let mut out = (*inner).clone();
        for s in list.iter().flatten() {
            s.instance_types(&mut out);
        }
        Arc::new(out)
    };
    match at {
        Associating::Map(actuals) => {
            let mut out = substituted(&[Some(Subst::mapped(db, project, actuals))]);
            // One that names a package of the same generic list without an
            // actual here is not known.
            if let Some(Uninstantiated::Package(c)) = &out.of
                && named_beside(c, formal)
            {
                Arc::make_mut(&mut out).of = None;
            }
            out
        }
        Associating::Instance(site) => {
            let types = instance_types(db, project, site.clone());
            match &types.of {
                Some(Uninstantiated::Package(target)) => {
                    let depth = match target {
                        Container::Unit(_) => 0,
                        Container::Decl(k) => k.region.len() as u32 + 1,
                    };
                    let key = DeclKey {
                        instance: Some(Arc::new(Instance::new(site.clone(), depth))),
                        ..formal.uninstantiated()
                    };
                    instance_types(db, project, Container::Decl(key))
                }
                // The generics of the subprogram, then, for a subprogram
                // named through a package instance, those of its package
                // (LRM 4.4).
                Some(Uninstantiated::Subprogram(target)) => substituted(&[
                    Some(Subst::mapped(db, project, types.clone())),
                    Subst::through(db, project, target),
                ]),
                None => Arc::default(),
            }
        }
    }
}

/// Whether two names of packages denote one package where they stand: they are
/// the same, or are once each interface package of a block around them is its
/// actual (LRM 6.5.5).
pub fn same_package(db: &dyn Db, project: Project, a: &Container, b: &Container) -> bool {
    let denoted = |c| crate::resolve::denoted_in_blocks(db, project, c);
    a == b || denoted(a) == denoted(b)
}

/// The same for two types, by the packages that declare them.
fn same_type(db: &dyn Db, project: Project, a: &Ty, b: &Ty) -> bool {
    let (Ty::Decl(x), Ty::Decl(y)) = (a, b) else {
        return a == b;
    };
    let container = |k: &DeclKey| k.instance.as_ref().map(|i| i.container.clone());
    a == b
        || (x.uninstantiated() == y.uninstantiated()
            && matches!((container(x), container(y)), (Some(x), Some(y))
                if same_package(db, project, &x, &y)))
}

/// Whether `c` is, or is seen through, an interface package of the generic
/// list that declares `formal`.
fn named_beside(c: &Container, formal: &DeclKey) -> bool {
    let mut at = Some(c);
    while let Some(Container::Decl(k)) = at {
        if k.arena == formal.arena && k.region == formal.region && k.instance == formal.instance {
            return true;
        }
        at = k.instance.as_ref().map(|i| &i.container);
    }
    false
}

/// The first generic whose actual in the package instance `actual` does not
/// match the one the generic map of an interface package gives it, where
/// `wanted` is that map at the instantiation (LRM 6.5.7.2 a). Two generic
/// types differ when their actuals have different base types, and two generic
/// packages when they denote different instances. Same-base subtypes,
/// constants and subprograms are not compared, nor actuals that depend on
/// a generic whose actual is not known here.
pub fn interface_map_mismatch(
    db: &dyn Db,
    project: Project,
    wanted: &InstanceTypes,
    actual: &Container,
) -> Option<DeclKey> {
    let found = instance_types(db, project, actual.clone());
    match (&wanted.of, &found.of) {
        (Some(Uninstantiated::Package(a)), Some(Uninstantiated::Package(b)))
            if same_package(db, project, a, b) => {}
        _ => return None,
    }
    let kind = |k: &DeclKey| {
        let base = k.uninstantiated();
        crate::resolve::decl_kind_query(db, base.arena.unit().file, base)
    };
    // An interface type or package stands for an actual not known here.
    let known_type = |t: &Ty| match t {
        Ty::Decl(k) => kind(k) != Some(DeclKind::InterfaceType),
        _ => true,
    };
    let known_package = |c: &Container| match c {
        Container::Decl(k) => !matches!(kind(k), Some(DeclKind::InterfacePackage { .. })),
        Container::Unit(_) => true,
    };
    wanted.actuals.iter().find_map(|(k, w)| {
        let differs = match (w, found.actual(k)?) {
            (Actual::Type(a), Actual::Type(b)) => {
                known_type(&a.base)
                    && known_type(&b.base)
                    && !same_type(db, project, &a.base, &b.base)
            }
            (Actual::Package(a), Actual::Package(b)) => {
                known_package(a) && known_package(b) && !same_package(db, project, a, b)
            }
            _ => false,
        };
        differs.then(|| k.clone())
    })
}

/// Rewrite the type of a declaration of an uninstantiated package as seen
/// through the instance `seen` carries.
pub(super) fn seen_through(db: &dyn Db, project: Project, t: &mut DeclTy, seen: &DeclKey) {
    let declared = crate::resolve::declared_generic(db, project, seen);
    if let Some(s) = Subst::through(db, project, declared.as_ref().unwrap_or(seen)) {
        s.decl_ty(t);
    }
}

/// The subprogram or predefined operation `o`, written in an uninstantiated
/// package, as the declaration `through` of an instance of the package sees
/// it. It asks for the types of whole arenas, so typing does not use it.
pub(crate) fn seen_overload(db: &dyn Db, project: Project, through: &DeclKey, o: &mut Overload) {
    let declared = crate::resolve::declared_generic(db, project, through);
    if let Some(s) = Subst::through(db, project, declared.as_ref().unwrap_or(through)) {
        s.operation(o);
    }
}

/// A substitution of generics by actuals.
pub(crate) struct Subst<'a> {
    db: &'a dyn Db,
    project: Project,
    /// The instance the declarations of the uninstantiated package are
    /// seen through, the package's arena and its region path there. None
    /// for a subprogram instance, whose profile alone is substituted.
    mark: Option<(Arc<Instance>, Arena, Arc<[RegionSeg]>)>,
    /// Where the body of the package is, for what is written in it: its arena
    /// and region path there.
    body: Option<(Arena, Arc<[RegionSeg]>)>,
    actuals: Arc<InstanceTypes>,
    /// For an instance whose uninstantiated package is itself declared in
    /// an instance, as `new i.y` or one written in the generic package
    /// around both, the substitution of that one: the declarations of the
    /// package around the uninstantiated one are seen through it (LRM 4.9).
    around: Option<Rc<Subst<'a>>>,
    /// That of the instance in which the instance is written, whose names
    /// its generic map has.
    outer: Option<Rc<Subst<'a>>>,
}

impl<'a> Subst<'a> {
    fn through(db: &'a dyn Db, project: Project, seen: &DeclKey) -> Option<Self> {
        let instance = seen.instance.clone()?;
        let depth = (instance.depth as usize).min(seen.region.len());
        let prefix: Arc<[RegionSeg]> = Arc::from(&seen.region[..depth]);
        let actuals = instance_types(db, project, instance.container.clone());
        // Each step leaves one enclosing package, so there are as many as
        // the region path of the declaration is long.
        let around = match &actuals.of {
            Some(Uninstantiated::Package(Container::Decl(p)))
                if p.instance
                    .as_ref()
                    .is_some_and(|i| i.depth < instance.depth) =>
            {
                Self::through(db, project, p).map(Rc::new)
            }
            _ => None,
        };
        Some(Self {
            db,
            project,
            mark: Some((instance, seen.arena, prefix)),
            body: None,
            actuals,
            around,
            outer: None,
        })
    }

    /// The substitution for what is written in the declaration or the body
    /// of the uninstantiated package of the instance `site`, whose actuals
    /// `types` are as `outer`, the one for the instance around it, has them
    /// (see [`Self::seen`]). `around` is the one for what is around the
    /// uninstantiated package.
    pub(crate) fn of_instance(
        db: &'a dyn Db,
        project: Project,
        site: &Container,
        types: Arc<InstanceTypes>,
        around: Option<Rc<Self>>,
        outer: Option<Rc<Self>>,
    ) -> Option<Self> {
        let shape = super::shape(db, project, site, types.of.as_ref()?)?;
        Some(Self {
            db,
            project,
            body: (shape.below.clone()).map(|p| (shape.body.unwrap_or(shape.spec), p)),
            mark: Some((shape.inst, shape.spec, shape.prefix)),
            actuals: types,
            around,
            outer,
        })
    }

    /// The actuals `types` of an instance that is written in the package of
    /// this one, as this instance has them (LRM 4.9).
    pub(crate) fn seen(&self, mut types: Arc<InstanceTypes>) -> Arc<InstanceTypes> {
        self.instance_types(Arc::make_mut(&mut types));
        types
    }

    /// The declaration `k` that the generic map of the instance names.
    pub(crate) fn given(&self, k: &mut DeclKey) {
        let mut at = self.outer.as_deref();
        while let Some(s) = at {
            s.key(k);
            at = s.outer.as_deref();
        }
    }

    fn mapped(db: &'a dyn Db, project: Project, actuals: Arc<InstanceTypes>) -> Self {
        Self {
            db,
            project,
            mark: None,
            body: None,
            actuals,
            around: None,
            outer: None,
        }
    }

    /// Whether an unmarked key is a declaration of the uninstantiated
    /// package.
    fn inside(&self, k: &DeclKey) -> bool {
        k.instance.is_none()
            && match &self.mark {
                Some((_, arena, prefix)) => {
                    (k.arena == *arena && k.region.starts_with(prefix))
                        || self.body.as_ref().is_some_and(|(arena, prefix)| {
                            k.arena == *arena && k.region.starts_with(prefix)
                        })
                }
                None => true,
            }
    }

    /// The substitution of the innermost instance whose uninstantiated
    /// package declares the unmarked key `k`: this one or one around it.
    fn of(&self, k: &DeclKey) -> Option<&Self> {
        let mut at = Some(self);
        while let Some(s) = at {
            if s.inside(k) {
                return Some(s);
            }
            at = s.around.as_deref();
        }
        None
    }

    /// The actual of a generic this substitution replaces.
    fn actual(&self, k: &DeclKey) -> Option<&Actual> {
        self.of(k)?.actuals.actual(k)
    }

    pub(crate) fn key(&self, k: &mut DeclKey) {
        match &k.instance {
            None => {
                if let Some((instance, ..)) = self.of(k).and_then(|s| s.mark.as_ref()) {
                    k.instance = Some(instance.clone());
                }
            }
            Some(j) => {
                if let Container::Decl(c) = &j.container {
                    let container = self.container_key(c);
                    if container != j.container {
                        k.instance = Some(Arc::new(Instance::new(container, j.depth)));
                    }
                }
            }
        }
    }

    fn instance_types(&self, t: &mut InstanceTypes) {
        for (_, a) in &mut t.actuals {
            match a {
                Actual::Type(t) => self.subtype(t),
                Actual::Package(c) => self.container(c),
            }
        }
        if let Some(Uninstantiated::Package(c)) = &mut t.of {
            self.container(c);
        }
    }

    fn container(&self, c: &mut Container) {
        if let Container::Decl(k) = c {
            *c = self.container_key(k);
        }
    }

    /// A package instance or interface package declared in the
    /// uninstantiated package, seen through the instance: an interface
    /// package is its actual (LRM 6.5.5).
    fn container_key(&self, c: &DeclKey) -> Container {
        if let Some(Actual::Package(p)) = self.actual(c) {
            return p.clone();
        }
        let mut c = c.clone();
        self.key(&mut c);
        Container::Decl(c)
    }

    /// The actual subtype a generic type `k` denotes in this substitution:
    /// a generic of the uninstantiated unit, or, once `key` has carried it
    /// to another instance, a generic type of that instance, as the
    /// generic types of an interface package are those of its actual
    /// (LRM 6.5.3, 6.5.5). `k` is rewritten by `key` otherwise.
    fn generic(&self, k: &mut DeclKey) -> Option<Subtype> {
        if let Some(Actual::Type(a)) = self.actual(k) {
            return Some((**a).clone());
        }
        self.key(k);
        let instance = k.instance.as_ref()?;
        let base = k.uninstantiated();
        if crate::resolve::decl_kind_query(self.db, base.arena.unit().file, base.clone())
            != Some(DeclKind::InterfaceType)
        {
            return None;
        }
        match instance_types(self.db, self.project, instance.container.clone()).actual(&base) {
            Some(Actual::Type(a)) => Some((**a).clone()),
            _ => None,
        }
    }

    pub(crate) fn ty(&self, t: &mut Ty) {
        if let Ty::Decl(k) = t
            && let Some(a) = self.generic(k)
        {
            *t = a.base;
        }
    }

    fn subtype(&self, s: &mut Subtype) {
        let generic = match &s.base {
            Ty::Decl(k) => Some(k.clone()),
            _ => None,
        };
        let actual = match &mut s.base {
            Ty::Decl(k) => self.generic(k),
            _ => None,
        };
        if let Some(a) = actual {
            // A generic type takes no constraint (LRM 6.3): the subtype has
            // that of the actual. A subtype declared of it keeps its own
            // mark, and a resolution function its indication names.
            let mark = s.mark.take().filter(|m| Some(m) != generic.as_ref());
            let resolution = s.resolution.take();
            *s = a;
            if let Some(mut r) = resolution {
                self.resolution(&mut r);
                s.resolution = Some(r);
            }
            if let Some(mut m) = mark {
                self.key(&mut m);
                s.mark = Some(m);
            }
            return;
        }
        if let Some(m) = &mut s.mark {
            self.key(m);
        }
        if let Some(r) = &mut s.resolution {
            self.resolution(r);
        }
    }

    fn resolution(&self, r: &mut ResolutionInd) {
        match r {
            ResolutionInd::Function(k) => self.key(k),
            ResolutionInd::Element(r) => self.resolution(r),
            ResolutionInd::Record(list) => {
                for (_, r) in list {
                    self.resolution(r);
                }
            }
            ResolutionInd::Unknown => {}
        }
    }

    fn profile(&self, p: &mut Profile) {
        for param in &mut p.params {
            self.subtype(&mut param.subtype);
        }
        if let Some(r) = &mut p.result {
            self.subtype(r);
        }
    }

    /// `o`, written in the package, as the instance has it. A predefined
    /// operation is that of the same name and signature of what its type is
    /// there, such as the `=` of the actual of a generic type (LRM 4.9,
    /// 6.5.3). Its index can differ: an array of a generic type has fewer
    /// operations than one of a discrete type (LRM 5.3.2.4, 9.2.3). None for
    /// one in error, which has no operation, and no index then.
    pub(crate) fn operation(&self, o: &mut Overload) -> Option<()> {
        let written = o.clone();
        self.overload(o);
        let (Overload::Implicit(before, _), Overload::Implicit(t, i)) = (&written, o) else {
            return Some(());
        };
        if t == before {
            return Some(());
        }
        let ops = super::implicit_ops(self.db, self.project, before);
        let op = ops.get(*i as usize)?;
        let mut like = op.signature();
        for t in like.params.iter_mut().chain(&mut like.result) {
            self.ty(t);
        }
        let ops = super::implicit_ops(self.db, self.project, t);
        let same = |o: &ImplicitOp| o.name == op.name && o.signature() == like;
        let at = ops.iter().position(same);
        *i = at.map_or(u32::MAX, |i| i as u32);
        at.map(|_| ())
    }

    fn overload(&self, o: &mut Overload) {
        match o {
            Overload::Decl(k) => self.key(k),
            // Which operation of the type it is there, `operation` finds.
            Overload::Implicit(t, _) => self.ty(t),
        }
    }

    pub(crate) fn decl_ty(&self, t: &mut DeclTy) {
        match t {
            DeclTy::Type(td) => {
                // The generic type itself denotes its actual subtype.
                if let Ty::Decl(k) = &td.ty
                    && let Some(Actual::Type(a)) = self.actual(k)
                {
                    *t = DeclTy::Subtype((**a).clone());
                    return;
                }
                self.ty(&mut td.ty);
                match &mut td.kind {
                    TypeKind::Array {
                        indices, element, ..
                    } => {
                        for i in indices {
                            if let Some(s) = &mut i.subtype {
                                self.subtype(s);
                            }
                        }
                        self.subtype(element);
                    }
                    TypeKind::Record { fields } => {
                        for (_, s) in Arc::make_mut(fields) {
                            self.subtype(s);
                        }
                    }
                    TypeKind::Access { designated: s } | TypeKind::File { of: s, .. } => {
                        self.subtype(s)
                    }
                    _ => {}
                }
            }
            DeclTy::Subtype(s) | DeclTy::Object(s) | DeclTy::Attribute(s) => self.subtype(s),
            DeclTy::Subprogram(p) => self.profile(p),
            DeclTy::Literal(ty) | DeclTy::Unit(ty) => self.ty(ty),
            DeclTy::Alias(a) => match a {
                AliasTy::Object(s) | AliasTy::Type { subtype: s, .. } => self.subtype(s),
                AliasTy::Subprogram { target, profile } => {
                    self.overload(target);
                    self.profile(profile);
                }
                AliasTy::Other => {}
            },
            DeclTy::Untyped(_) | DeclTy::None => {}
        }
    }
}

/// The type of `formal`, a generic or port of the unit `actuals` gives the
/// generic actuals of, with each generic type replaced by the subtype its
/// actual denotes and each type of a generic package by that of the
/// package instance its actual denotes (LRM 6.5.3, 6.5.5, 6.5.7.2). The one
/// substitution of subprogram instances and of the generic maps of
/// entities, components and blocks.
pub fn mapped_type(
    db: &dyn Db,
    project: Project,
    actuals: Arc<InstanceTypes>,
    formal: &DeclKey,
) -> DeclTy {
    let mut t = super::decl_type(db, project, formal);
    Subst::mapped(db, project, actuals).decl_ty(&mut t);
    t
}

/// The subtype the actual `e` of a generic type in `arena` denotes, None
/// when it denotes none (LRM 6.5.7.2), with the diagnostics of checking it
/// as a subtype indication.
pub fn type_actual(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    e: ExprId,
) -> (Option<Subtype>, Vec<super::Issue>) {
    let mut t = Typer::open(db, project, arena);
    let s = t.type_actual(e).ok();
    (s, t.into_issues())
}
