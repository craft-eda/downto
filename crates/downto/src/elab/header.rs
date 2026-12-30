//! The header of a block: its generics and ports (LRM 14.3), for the
//! block equivalent to a design entity, a block statement with a header
//! (11.2, 14.5.2) and the block equivalent to a component declaration
//! (11.7.2).
//!
//! Each generic constant is elaborated in the order of the generic clause
//! (14.3.2, 14.3.3.1): its subtype indication, which may name the generics
//! before it, then its value, from the actual of the generic map, from the
//! host at the root, or from its default when it is unassociated or
//! associated with `open` (6.5.6.2). The value is converted to the subtype
//! of the formal and must belong to it (14.3.3.2). Then each port: its
//! subtype indication, with each index range it leaves open taken from its
//! actual (5.3.2.2 e 1, e 3); a signal actual must have an element matching
//! each element of the formal, and the value of an expression actual must
//! belong to the formal's subtype (14.3.5). An actual with `inertial`, or
//! an expression that is not globally static, goes through an anonymous
//! signal of the formal's subtype and is not checked (6.5.6.3). The default
//! of an unassociated or open port of mode in gives its value and must
//! belong to its subtype (14.3.5, 14.7.3.4). A signal actual with more
//! elements than the port is legal: each element of the port is associated
//! with its match (6.5.7.1), and the rest of the actual is unconnected,
//! which is a warning.
//!
//! When a component instance is bound, the formals of its design entity
//! take the locals of the component as actuals (11.7.2): the value of a
//! local generic, and the subtype of a local port as a signal actual.
//!
//! A generic type denotes the subtype its actual denotes (6.5.3), from the
//! generic map or, for a bound component, its local generic type; the header
//! keeps that subtype and its resolution, for the sources of its signals.
//!
//! A generic package denotes the instance its actual names (6.5.5,
//! 14.3.3.5), elaborated where it is declared.
//!
//! The associations of a formal by its parts are checked together and give
//! one value or subtype ([`super::parts`], 5.3.2.2 e 2, 6.5.7.1). A port that
//! a conversion function or type conversion stands between and its actual
//! takes the index ranges it leaves open from the parameter or result of the
//! function or from the type mark (5.3.2.2 e 3).
//!
//! Not elaborated: a formal by its parts where its type is that of a generic,
//! and by parts or through a conversion in a binding indication. Whatever
//! depends on them is unknown and is never diagnosed.
use super::block::{Generic, mode_word};
use super::parts::{self, Piece};
use super::show::Show;
use super::typed::{Names, Scope, SubActual, TypeActual, TypeScope};
use super::{ElabIssue, code};
use crate::base::FastSet;
use crate::db::{Db, Project};
use crate::eval::subtype::Pairs;
use crate::eval::{Const, DeclVal, Ev, PackageActual, Severity, Stop, Sub, Why, fill};
use crate::hir::{
    self, Actual, Assoc, DeclData, DeclId, DeclKind, Expr, ExprId, ItemTree, ListKind, Mode,
    ObjectClass, Owner, RegionId, SubprogramDefault,
};
use crate::index::UnitSource;
use crate::ir::FastMap;
use crate::resolve::{Arena, Container, DeclKey, Def, Res, Table};
use crate::ty;
use std::sync::Arc;

type R<T> = Result<T, Stop>;

/// Where the actuals of a header come from.
pub(super) enum Actuals<'x, 'a> {
    /// The generic and port maps of an instantiation or block header,
    /// evaluated in the arena that holds them.
    Map {
        ev: &'x mut Ev<'a>,
        arena: Arena,
        exprs: &'x [Expr],
        res: &'x FastMap<ExprId, Res>,
        /// The resolutions of the generic types in scope where the map is.
        types: &'x FastMap<DeclKey, super::drivers::Res>,
        /// What the generic types and subprograms in scope there denote.
        scope: Scope<'x>,
        generic_map: Option<&'x [Assoc]>,
        port_map: Option<&'x [Assoc]>,
    },
    /// The root: host values of generics by name.
    Host(&'x [(String, String)]),
    /// The locals of a component instance, associated with the formals of
    /// the design entity it is bound to, one slot per formal (LRM 7.3.2,
    /// 7.3.3, 11.7.2).
    Bound {
        locals: &'x Locals,
        generics: Vec<Slot>,
        ports: Vec<Slot>,
    },
}

/// One local generic or port of a component instance, elaborated.
#[derive(Debug, Clone)]
pub(super) struct Local {
    pub key: DeclKey,
    pub mode: Mode,
    /// The value of a local generic.
    pub generic: Option<Generic>,
    /// The subtype of a local port.
    pub port: Option<R<Sub>>,
    /// Where the local is declared: its subtype indication.
    pub arena: Arena,
    pub at: ExprId,
    /// For a package that a binding indication names: what its generics
    /// denote as they are seen through the generic package it is for.
    pub names: Option<Names>,
}

/// The locals of a component instance (LRM 11.7.2).
#[derive(Debug, Clone, Default)]
pub(super) struct Locals {
    pub generics: Vec<Local>,
    pub ports: Vec<Local>,
    /// What the local generic types denote.
    pub types: Option<Arc<TypeScope>>,
}

/// How one formal is associated.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Slot {
    /// Not associated, or associated with `open`.
    Open,
    /// As a whole, with this actual.
    Whole(ExprId),
    /// As a whole, with `inertial` and this expression: through an
    /// anonymous signal of the formal's subtype (LRM 6.5.6.3).
    Inertial(ExprId),
    /// By its parts or through a conversion of its formal part; or, in a
    /// binding indication, with an actual that is not a local as a whole.
    Parts,
    /// As a whole, with the local of this index.
    Local(usize),
}

/// The formals of the interface lists of `region` of `tree`, in order: the
/// root region of an entity, a block statement's region, or the region of
/// a component declaration.
pub(crate) fn interface(
    tree: &ItemTree,
    table: &Table,
    region: RegionId,
    list: ListKind,
) -> Vec<(DeclId, DeclKey)> {
    let mut out = Vec::new();
    for e in &tree.region(region).entries {
        let hir::EntryKind::Interface(l) = e.kind else {
            continue;
        };
        if tree.region(l).owner != Owner::Interface(list) {
            continue;
        }
        for x in &tree.region(l).entries {
            if let hir::EntryKind::Decl(d) = x.kind
                && let Some(k) = table.key(d)
            {
                out.push((d, k.clone()));
            }
        }
    }
    out
}

/// The formal a formal part names wholly, or None when it names a part of
/// one or applies a conversion to it.
fn whole_formal(exprs: &[Expr], res: &FastMap<ExprId, Res>, f: ExprId) -> Option<DeclKey> {
    match exprs.get(f.0 as usize)? {
        Expr::Name(_) => match res.get(&f)? {
            Res::Formal(Some(Def::Decl(k))) => Some(k.uninstantiated()),
            _ => None,
        },
        _ => None,
    }
}

/// The formal designator of the formal part `f` and the simple name at its
/// root, which `formal` knows as that of a formal. A formal part converts its
/// designator where the root of its prefixes is no formal but that of its
/// only argument is (LRM 6.5.7.1).
fn designator_of(
    exprs: &[Expr],
    f: ExprId,
    formal: &dyn Fn(ExprId) -> bool,
) -> Option<(ExprId, ExprId)> {
    let root = |mut e: ExprId| loop {
        match exprs.get(e.0 as usize)? {
            Expr::Name(_) => return formal(e).then_some(e),
            Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. } => e = *prefix,
            _ => return None,
        }
    };
    if let Some(r) = root(f) {
        return Some((f, r));
    }
    let Expr::Apply { args, .. } = exprs.get(f.0 as usize)? else {
        return None;
    };
    let [a] = args.as_slice() else {
        return None;
    };
    match (&a.formal, &a.actual) {
        (None, Actual::Expr(x)) => Some((*x, root(*x)?)),
        _ => None,
    }
}

/// The formal designator of the formal part `f`, and its formal.
pub(super) fn designated(
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    f: ExprId,
) -> Option<(ExprId, DeclKey)> {
    let formal = |e: ExprId| matches!(res.get(&e), Some(Res::Formal(Some(Def::Decl(_)))));
    let (x, root) = designator_of(exprs, f, &formal)?;
    match res.get(&root)? {
        Res::Formal(Some(Def::Decl(k))) => Some((x, k.uninstantiated())),
        _ => None,
    }
}

/// The formal a formal part names, as a whole or not.
pub(super) fn formal_of(exprs: &[Expr], res: &FastMap<ExprId, Res>, f: ExprId) -> Option<DeclKey> {
    designated(exprs, res, f).map(|(_, k)| k)
}

/// The formal of `formals` whose simple name a formal part left to
/// elaboration names, and whether it names it as a whole: the formal part
/// of an incremental binding indication (LRM 7.3.2.1).
fn deferred_formal(
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    formals: &[(DeclId, DeclKey)],
    f: ExprId,
) -> Option<(usize, bool)> {
    let formal = |e: ExprId| matches!(res.get(&e), Some(Res::Formal(None)));
    let (_, root) = designator_of(exprs, f, &formal)?;
    let Expr::Name(n) = exprs.get(root.0 as usize)? else {
        return None;
    };
    let j = formals.iter().position(|(_, k)| &k.name == n)?;
    Some((j, root == f))
}

/// Whether a named association of the map of a binding indication names
/// no formal of `formals`: a formal name resolution reported, so that the
/// binding is not elaborated and the formals it would have associated are
/// not reported again as left without an actual.
pub(super) fn names_no_formal(
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    formals: &[(DeclId, DeclKey)],
    map: &[Assoc],
) -> bool {
    map.iter().any(|a| {
        let Some(f) = a.formal else {
            return false;
        };
        formal_of(exprs, res, f).is_none() && deferred_formal(exprs, res, formals, f).is_none()
    })
}

/// The names that several generic subprograms of `formals` share, as those of
/// different profiles can (LRM 12.3).
pub(super) fn shared_names(
    db: &dyn Db,
    formals: &[(DeclId, DeclKey)],
) -> FastSet<crate::base::Name> {
    let mut met = FastSet::default();
    let mut out = FastSet::default();
    for (_, k) in formals {
        if !met.insert(&k.name)
            && matches!(
                ty::decl_kind(db, k),
                Some(DeclKind::InterfaceSubprogram { .. })
            )
        {
            out.insert(k.name.clone());
        }
    }
    out
}

/// Whether every association of the map `map` that names one of the generic
/// subprograms `same`, which have one designator, is known to be for one of
/// them: typing chose it by the profile of the actual (LRM 12.5).
fn told(
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    same: &[&DeclKey],
    map: Option<&[Assoc]>,
    scope: Scope<'_>,
) -> bool {
    let given = map.unwrap_or(&[]).iter().filter(|a| {
        let named = a.formal.and_then(|f| whole_formal(exprs, res, f));
        !matches!(a.actual, Actual::Open) && named.is_some_and(|k| same.contains(&&k))
    });
    let chosen = |k: &&&DeclKey| scope.chosen.contains_key(&(scope.at, (**k).clone()));
    given.count() <= same.iter().filter(chosen).count()
}

/// The association of each formal with the map, by position or by name
/// (LRM 6.5.7.1). A name of `shared`, which generic subprograms have in common,
/// leaves them unknown. A fault in the map was reported by typing; a formal it
/// touches is left unknown. With `local`, the actuals of a binding
/// indication: an actual that names one of `locals` as a whole is
/// associated with that local, and any other is the whole actual, which
/// the binding evaluates in the unit that holds it.
pub(super) fn associate(
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    formals: &[(DeclId, DeclKey)],
    map: Option<&[Assoc]>,
    locals: Option<&[Local]>,
    shared: &FastSet<crate::base::Name>,
) -> Vec<Slot> {
    let mut slots = vec![Slot::Open; formals.len()];
    let Some(map) = map else {
        return slots;
    };
    let index: FastMap<&DeclKey, usize> = formals
        .iter()
        .enumerate()
        .map(|(i, (_, k))| (k, i))
        .collect();
    for (i, a) in map.iter().enumerate() {
        let (actual, inertial) = match a.actual {
            Actual::Expr(x) => (Some(x), false),
            Actual::Inertial(x) => (Some(x), true),
            _ => (None, false),
        };
        let at = match a.formal {
            None => (i < formals.len()).then_some((i, true)),
            Some(f) => match whole_formal(exprs, res, f) {
                Some(k) => index.get(&k).map(|&j| (j, true)),
                None => match formal_of(exprs, res, f) {
                    Some(k) => index.get(&k).map(|&j| (j, false)),
                    // The formals of an incremental binding indication are
                    // those of the primary binding, which name resolution
                    // leaves to elaboration (LRM 7.3.2.1): a simple name
                    // names the formal of that name.
                    None if locals.is_some() => deferred_formal(exprs, res, formals, f),
                    None => None,
                },
            },
        };
        let Some((j, whole)) = at else {
            continue;
        };
        let name = &formals[j].1.name;
        if a.formal.is_some() && whole && shared.contains(name) {
            if actual.is_some() {
                for (slot, (_, k)) in slots.iter_mut().zip(formals) {
                    if k.name == *name && matches!(slot, Slot::Open) {
                        *slot = Slot::Parts;
                    }
                }
            }
            continue;
        }
        let local = |x: ExprId| -> Slot {
            let named = match (exprs.get(x.0 as usize), res.get(&x)) {
                (Some(Expr::Name(_)), Some(Res::Def(Def::Decl(k)))) => Some(k),
                _ => None,
            };
            named
                .and_then(|k| locals?.iter().position(|l| &l.key == k))
                .map_or(Slot::Whole(x), Slot::Local)
        };
        slots[j] = match (whole, actual, slots[j]) {
            (true, Some(x), Slot::Open) if locals.is_some() && !inertial => local(x),
            (true, Some(_), Slot::Open) if locals.is_some() => Slot::Parts,
            (true, Some(x), Slot::Open) if inertial => Slot::Inertial(x),
            (true, Some(x), Slot::Open) => Slot::Whole(x),
            (true, None, Slot::Open) => Slot::Open,
            _ => Slot::Parts,
        };
    }
    slots
}
/// The element-by-element match of a formal port and the signal actual
/// associated with it (LRM 9.2.3): the number of index values in each
/// dimension, at every level of arrays and records. With `short`, the first
/// place where the actual has fewer elements than the port; without, the
/// first where it has more, naming the index values of the actual left
/// without a match.
fn mismatch(show: &Show<'_>, formal: &Sub, actual: &Sub, short: bool) -> Option<String> {
    let mut met = Pairs::default();
    let found = mismatch_of(show, formal, actual, short, &Level::Whole, &mut met);
    show.db().note_steps("matched subtype", 1 + met.len());
    found
}

/// The level of a port and its actual that is compared, written as what it
/// is of the whole, such as `each element of ` in an array of arrays. It
/// becomes text only in the report of a mismatch, as its length grows with
/// the depth.
enum Level<'a> {
    Whole,
    Elements(&'a Level<'a>),
    Element(&'a crate::base::Name, &'a Level<'a>),
}

impl std::fmt::Display for Level<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut level = self;
        loop {
            level = match level {
                Level::Whole => return Ok(()),
                Level::Elements(of) => {
                    f.write_str("each element of ")?;
                    of
                }
                Level::Element(n, of) => {
                    write!(f, "element {n} of ")?;
                    of
                }
            };
        }
    }
}

fn mismatch_of(
    show: &Show<'_>,
    formal: &Sub,
    actual: &Sub,
    short: bool,
    of: &Level<'_>,
    met: &mut Pairs,
) -> Option<String> {
    // A subtype matches itself.
    if formal.address() == actual.address() || !met.first(formal, actual) {
        return None;
    }
    match (formal, actual) {
        (Sub::Array(f), Sub::Array(a)) => {
            if let (Some(fb), Some(ab)) = (&f.bounds, &a.bounds) {
                for (d, (x, y)) in fb.iter().zip(ab).enumerate() {
                    if x.len() == y.len() || (y.len() < x.len()) != short {
                        continue;
                    }
                    let dim = if fb.len() > 1 {
                        format!(" in dimension {}", d + 1)
                    } else {
                        String::new()
                    };
                    let mut text = format!(
                        "{} elements in {of}the port and {} in {of}its actual{dim}",
                        x.len(),
                        y.len()
                    );
                    if !short {
                        // The elements of the actual match those of the
                        // port from its left bound on (9.2.3).
                        let step: i128 = match y.dir {
                            crate::eval::value::Dir::To => 1,
                            crate::eval::value::Dir::Downto => -1,
                        };
                        let first = (i128::from(y.left) + step * x.len() as i128) as i64;
                        let idx = a.index.get(d);
                        text.push_str(&if first == y.right {
                            format!("; index {} of {of}the actual", show.bound(first, idx))
                        } else {
                            format!(
                                "; indices {} {} {} of {of}the actual",
                                show.bound(first, idx),
                                y.dir.word(),
                                show.bound(y.right, idx)
                            )
                        });
                    }
                    return Some(text);
                }
            }
            mismatch_of(
                show,
                &f.element,
                &a.element,
                short,
                &Level::Elements(of),
                met,
            )
        }
        (Sub::Record(f), Sub::Record(a)) => {
            f.fields.iter().zip(&a.fields).find_map(|((n, x), (_, y))| {
                mismatch_of(show, x, y, short, &Level::Element(n, of), met)
            })
        }
        _ => None,
    }
}

/// Whether an array subtype leaves an index range open, at any level.
pub(super) fn open(s: &Sub) -> bool {
    s.any(|s| matches!(s, Sub::Array(a) if a.bounds.is_none()))
}

/// The value of a generic constant as it may be kept: one that is or holds
/// an access value, a file object or a protected object belongs to the
/// evaluation that made it, and no generic constant may be one (LRM 5.3.1,
/// 6.5.2), so it defers.
fn const_of(v: crate::eval::Value, sub: Sub, global: bool) -> Result<Const, Stop> {
    if v.holds_object() {
        return Err(Stop::NotStatic(Why::Typing));
    }
    Ok(Const {
        value: v,
        sub,
        global,
    })
}

/// The generics and ports of one block, elaborated, in the order of their
/// declarations.
pub(super) struct Elaborated {
    pub generics: Vec<(DeclKey, Generic)>,
    pub ports: Vec<(DeclKey, R<Sub>)>,
    /// What the generic types denote, as typing names it.
    pub types: Names,
    /// The subtype of each port of the root that leaves an index range open
    /// (LRM 5.3.2.2), which `ports` does not have.
    pub open: Vec<(DeclKey, Sub)>,
}

/// Elaborate the header of the block whose interface lists are those of
/// `region` of `unit`, with `ev` an evaluator of that unit in the
/// environment of the enclosing block. Issues found while evaluating are
/// appended to `issues`: those of actuals in the arena of the map, and
/// those of defaults in the unit. An error is a host value that names no
/// generic or is no value of its subtype.
#[allow(clippy::too_many_arguments)]
pub(super) fn elaborate(
    db: &dyn Db,
    project: Project,
    ev: &mut Ev<'_>,
    unit: UnitSource,
    region: RegionId,
    mut actuals: Actuals<'_, '_>,
    issues: &mut Vec<ElabIssue>,
) -> Result<Elaborated, String> {
    let earena = Arena::Unit(unit);
    let tree = hir::item_tree(db, unit);
    let data = hir::decl_exprs(db, unit);
    let (file, ast, key) = crate::infer::split(earena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let generics = interface(&tree, &table, region, ListKind::Generic);
    let ports = interface(&tree, &table, region, ListKind::Port);
    ev.spend((generics.len() + ports.len()) as u64);
    let (gslots, pslots) = match &mut actuals {
        Actuals::Map {
            exprs,
            res,
            generic_map,
            port_map,
            ..
        } => {
            db.note_steps(
                "elab association",
                generics.len()
                    + ports.len()
                    + generic_map.map_or(0, <[Assoc]>::len)
                    + port_map.map_or(0, <[Assoc]>::len),
            );
            (
                associate(
                    exprs,
                    res,
                    &generics,
                    *generic_map,
                    None,
                    &shared_names(db, &generics),
                ),
                associate(exprs, res, &ports, *port_map, None, &FastSet::default()),
            )
        }
        Actuals::Host(_) => (
            vec![Slot::Open; generics.len()],
            vec![Slot::Open; ports.len()],
        ),
        Actuals::Bound {
            generics: g,
            ports: p,
            ..
        } => (std::mem::take(g), std::mem::take(p)),
    };
    if let Actuals::Host(values) = &actuals {
        for (name, _) in values.iter() {
            let n = crate::base::Name::new(name);
            if !generics.iter().any(|(_, k)| k.name == n) {
                return Err(format!("the root has no generic {name}"));
            }
        }
    }
    let bound = matches!(actuals, Actuals::Bound { .. });
    let show = Show::new(db, project);
    let mut out_generics = Vec::with_capacity(generics.len());
    let mut out_types = Names::default();
    // The associations of each formal, where one is associated by parts.
    let (mut by_generic, mut by_port) = (None, None);
    for (i, ((d, k), slot)) in generics.iter().zip(&gslots).enumerate() {
        // Each generic has a place of its own in the order of elaboration
        // (LRM 14.3.2), as each port after them.
        set_place(ev, &mut actuals, i + 1);
        let decl = tree.decl(*d);
        let DeclKind::InterfaceObject {
            class: ObjectClass::Constant,
            ..
        } = decl.kind
        else {
            // A generic type denotes the subtype of its actual (LRM 6.5.3),
            // which the generics and ports after it may name.
            // A generic package denotes the instance its actual names (LRM
            // 6.5.5, 14.3.3.5), whose declarations they may name too.
            if matches!(decl.kind, DeclKind::InterfacePackage { .. })
                && let Some((p, types)) = package_actual(db, project, k, slot, &mut actuals, ev)
            {
                out_types.extend(types);
                if let Some(p) = &p {
                    ev.bind_package(&crate::resolve::Container::Decl(k.clone()), p);
                }
                out_generics.push((k.clone(), p.map_or(Generic::Other, Generic::Package)));
                continue;
            }
            // A generic subprogram denotes the subprogram of its actual or
            // default (LRM 6.5.4, 14.3.3.4).
            if let DeclKind::InterfaceSubprogram { default, .. } = decl.kind {
                let actual = match (slot, &actuals) {
                    (Slot::Open, Actuals::Host(_)) if default != SubprogramDefault::Name => None,
                    (Slot::Local(i), Actuals::Bound { locals, .. }) => {
                        match &locals.generics[*i].generic {
                            Some(Generic::Subprogram(s)) => Some(s.clone()),
                            _ => None,
                        }
                    }
                    (Slot::Open, _) if default == SubprogramDefault::Name => {
                        default_subprogram(db, project, k, &out_generics, &out_types)
                    }
                    (
                        _,
                        Actuals::Map {
                            scope,
                            exprs,
                            res,
                            generic_map,
                            ..
                        },
                    ) => scope.chosen(db, project, k).or_else(|| {
                        let same = generics.iter().map(|(_, k)| k);
                        let same: Vec<_> = same.filter(|x| x.name == k.name).collect();
                        let open = matches!(slot, Slot::Parts)
                            && default == SubprogramDefault::Name
                            && !scope.chosen.contains_key(&(scope.at, k.clone()))
                            && told(exprs, res, &same, *generic_map, *scope);
                        open.then(|| default_subprogram(db, project, k, &out_generics, &out_types))
                            .flatten()
                    }),
                    _ => None,
                };
                let actual = actual.map_or(Generic::Other, Generic::Subprogram);
                out_generics.push((k.clone(), actual));
                continue;
            }
            let actual = match decl.kind {
                DeclKind::InterfaceType => type_actual(db, project, slot, &mut actuals),
                _ => None,
            };
            match actual {
                Some((sub, res, ty)) => {
                    ev.bind_instance(k.clone(), DeclVal::Subtype(Ok(sub.clone())));
                    out_generics.push((k.clone(), Generic::Type { sub, res }));
                    out_types.types.push((k.clone(), ty));
                }
                None => out_generics.push((k.clone(), Generic::Other)),
            }
            continue;
        };
        let Some(DeclData::Object { subtype, init }) = data.decls.get(d.0 as usize).cloned() else {
            out_generics.push((k.clone(), Generic::Value(Err(Stop::Failed))));
            continue;
        };
        let value: R<Const> = match ev.indication(subtype) {
            Err(s) => Err(s),
            Ok(sub) => {
                let host = match &actuals {
                    Actuals::Host(values) => values
                        .iter()
                        .find(|(n, _)| crate::base::Name::new(n) == k.name)
                        .map(|(_, v)| v.clone()),
                    _ => None,
                };
                match (slot, host, &mut actuals) {
                    (_, Some(text), _) => {
                        let v = match ev.host_value(&text, &sub) {
                            Ok(Some(v)) => v,
                            Ok(None) => {
                                return Err(format!(
                                    "generic {}: {text} is no value of its type",
                                    k.name
                                ));
                            }
                            Err(_) => {
                                return Err(format!(
                                    "generic {}: a value of its type cannot be given here",
                                    k.name
                                ));
                            }
                        };
                        match ev.convert_to(ExprId(u32::MAX), v, &sub) {
                            Ok((v, s)) => const_of(v, s, false),
                            Err(_) => {
                                let why = ev
                                    .take_issues()
                                    .pop()
                                    .map_or_else(String::new, |i| format!(": {}", i.message));
                                return Err(format!("generic {}={text}{why}", k.name));
                            }
                        }
                    }
                    (Slot::Whole(x), None, Actuals::Map { ev: pev, .. }) => {
                        if !pev.is_typed(*x) {
                            Err(Stop::NotStatic(Why::Typing))
                        } else {
                            pev.global = false;
                            pev.expr_in(*x, Some(&sub)).and_then(|v| {
                                let (v, s) = pev.convert_to(*x, v, &sub)?;
                                const_of(v, s, pev.global)
                            })
                        }
                    }
                    // The value of the local generic, converted to the
                    // formal's subtype (LRM 14.3.3.2); a fault is reported
                    // at the local.
                    (Slot::Local(i), None, Actuals::Bound { locals, .. }) => {
                        let local = &locals.generics[*i];
                        match &local.generic {
                            Some(Generic::Value(Ok(c))) => {
                                match ev.convert_to(ExprId(u32::MAX), c.value.clone(), &sub) {
                                    Ok((v, s)) => const_of(v, s, c.global),
                                    Err(e) => {
                                        for i in ev.take_issues() {
                                            issues.push(ElabIssue {
                                                arena: local.arena,
                                                at: crate::eval::Loc::Expr(local.at),
                                                code: i.code,
                                                severity: i.severity,
                                                message: format!(
                                                    "{}, as the value of generic {} of the bound entity (LRM 14.3.3.2)",
                                                    i.message, k.name
                                                ),
                                                related: None,
                                                more: Vec::new(),
                                            });
                                        }
                                        Err(e)
                                    }
                                }
                            }
                            Some(Generic::Value(Err(s))) => Err(*s),
                            _ => Err(Stop::NotStatic(Why::Unsupported)),
                        }
                    }
                    (
                        Slot::Parts,
                        None,
                        Actuals::Map {
                            ev: pev,
                            arena,
                            exprs,
                            res,
                            generic_map: Some(map),
                            ..
                        },
                    ) => {
                        let by =
                            by_generic.get_or_insert_with(|| parts::by_formal(exprs, res, map));
                        let list = by.get(k).map_or(&[][..], Vec::as_slice);
                        let found = parts::pieces(pev, exprs, res, map, (i, list)).and_then(|p| {
                            generic_parts(pev, &show, *arena, &p, (&sub, &k.name), issues)
                        });
                        found.map_err(|f| faulted(f, *arena, issues))
                    }
                    (Slot::Parts | Slot::Inertial(_) | Slot::Local(_), ..) => {
                        Err(Stop::NotStatic(Why::Unsupported))
                    }
                    // Unassociated or open: the default (LRM 6.5.6.2,
                    // 14.3.3.1), checked like an actual (14.3.3.2).
                    _ => match init {
                        Some(e) => {
                            ev.global = false;
                            ev.expr_in(e, Some(&sub)).and_then(|v| {
                                let (v, s) = ev.convert_to(e, v, &sub)?;
                                const_of(v, s, ev.global)
                            })
                        }
                        None => {
                            if let Actuals::Host(_) = actuals {
                                issues.push(ElabIssue {
                                    arena: earena,
                                    at: crate::eval::Loc::Expr(subtype),
                                    code: code::ROOT_GENERIC,
                                    severity: Severity::Error,
                                    message: format!(
                                        "generic {} of the root has no default and no value is given (LRM 6.5.6.2)",
                                        k.name
                                    ),
                                    related: None,
                                    more: Vec::new(),
                                });
                            } else if bound {
                                issues.push(ElabIssue {
                                    arena: earena,
                                    at: crate::eval::Loc::Expr(subtype),
                                    code: code::UNASSOCIATED,
                                    severity: Severity::Error,
                                    message: format!(
                                        "generic {} has no actual in the binding of the component instance and no default (LRM 6.5.6.2, 7.3.3)",
                                        k.name
                                    ),
                                    related: None,
                                    more: Vec::new(),
                                });
                            }
                            // An instance's missing actual is reported by
                            // typing.
                            Err(Stop::Failed)
                        }
                    },
                }
            }
        };
        ev.bind_instance(k.clone(), DeclVal::Constant(value.clone()));
        out_generics.push((k.clone(), Generic::Value(value)));
    }
    // Ports, in the environment of every generic (LRM 14.3.4, 14.3.5). Every
    // port is elaborated before any port association (14.3.1), so the
    // associations have one place after that of the ports.
    let mut out_ports = Vec::with_capacity(ports.len());
    let mut out_open = Vec::new();
    set_place(ev, &mut actuals, generics.len() + 2);
    for (i, ((d, k), slot)) in ports.iter().zip(&pslots).enumerate() {
        let decl = tree.decl(*d);
        let mode = match decl.kind {
            DeclKind::InterfaceObject { mode, .. } => mode,
            _ => Mode::In,
        };
        let formal = match ev.decl(*d) {
            DeclVal::Object(s) => s,
            _ => Err(Stop::NotStatic(Why::Typing)),
        };
        let (subtype_at, init) = match data.decls.get(d.0 as usize) {
            Some(DeclData::Object { subtype, init }) => (*subtype, *init),
            _ => (ExprId(u32::MAX), None),
        };
        // Whether the port is unassociated or open, so that its default is
        // evaluated (LRM 14.3.5).
        let mut unconnected = false;
        let mut unconstrained = false;
        // The actuals of a port associated by its parts name the signals
        // they associate, and the external names among them are read here
        // (LRM 14.2), also where a fault ends the check of the associations.
        if let (
            Slot::Parts,
            Actuals::Map {
                ev: pev,
                exprs,
                res,
                port_map: Some(map),
                ..
            },
        ) = (slot, &mut actuals)
            && *crate::eval::project_externals_query(db, project)
        {
            let by = by_port.get_or_insert_with(|| parts::by_formal(exprs, res, map));
            for &i in by.get(k).into_iter().flatten() {
                if let Actual::Expr(x) | Actual::Inertial(x) = map[i].actual
                    && pev.is_typed(x)
                {
                    let before = pev.issues.len();
                    let _ = pev.actual_sub(x);
                    pev.issues.truncate(before);
                }
            }
        }
        let sub = match (formal, slot, &mut actuals) {
            (Err(s), ..) => Err(s),
            (Ok(f), Slot::Whole(x), Actuals::Map { ev: pev, arena, .. }) => {
                port_actual(pev, &show, *arena, &f, mode, *x, k.name.as_str(), issues)
            }
            (
                Ok(f),
                Slot::Parts,
                Actuals::Map {
                    ev: pev,
                    arena,
                    exprs,
                    res,
                    port_map: Some(map),
                    ..
                },
            ) => {
                let by = by_port.get_or_insert_with(|| parts::by_formal(exprs, res, map));
                let list = by.get(k).map_or(&[][..], Vec::as_slice);
                let found = parts::pieces(pev, exprs, res, map, (i, list))
                    .and_then(|p| port_parts(pev, &show, *arena, &p, &f, (mode, &k.name), issues));
                match found {
                    Ok(s) => Ok(s),
                    Err(fault) => {
                        let stop = faulted(fault, *arena, issues);
                        if open(&f) { Err(stop) } else { Ok(f) }
                    }
                }
            }
            // The port is associated with an anonymous signal of its own
            // subtype (LRM 6.5.6.3, 14.3.5), so the association checks
            // nothing; the actual gives only the index ranges the port
            // leaves open (5.3.2.2 e 3).
            (Ok(f), Slot::Inertial(x), Actuals::Map { ev: pev, arena, .. }) => {
                inertial_actual(pev, &show, *arena, &f, *x, k.name.as_str(), issues)
            }
            // A local port is the signal actual of the formal (LRM 11.7.2):
            // the association is checked as one of a signal (14.3.5), and a
            // fault is reported at the local.
            (Ok(f), Slot::Local(i), Actuals::Bound { locals, .. }) => {
                let local = &locals.ports[*i];
                match &local.port {
                    Some(Ok(actual)) => {
                        let mut report = |message: String, code, severity| {
                            issues.push(ElabIssue {
                                arena: local.arena,
                                at: crate::eval::Loc::Expr(local.at),
                                code,
                                severity,
                                message,
                                related: None,
                                more: Vec::new(),
                            });
                        };
                        signal_actual(&show, &f, actual, mode, k.name.as_str(), &mut report)
                    }
                    Some(Err(s)) if open(&f) => Err(*s),
                    _ if open(&f) => Err(Stop::NotStatic(Why::Unsupported)),
                    _ => Ok(f),
                }
            }
            (Ok(f), Slot::Parts | Slot::Local(_), _) => {
                if open(&f) {
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(f)
                }
            }
            // Unassociated or open (LRM 6.5.6.3, 14.3.5).
            (Ok(f), _, Actuals::Map { .. } | Actuals::Bound { .. }) => {
                unconnected = true;
                unconstrained = open(&f);
                if unconstrained {
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(f)
                }
            }
            // The ports of the root are associated by the host (LRM 14.2).
            (Ok(f), _, Actuals::Host(_)) => {
                if open(&f) {
                    out_open.push((k.clone(), f));
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(f)
                }
            }
        };
        // A port of mode in left without an actual needs a default, and a
        // port of another mode a constrained subtype (LRM 6.5.6.3). Typing
        // checks the maps of instantiations; a binding without a map, whose
        // associations are by name, is checked here.
        if bound && unconnected {
            let fault = match mode {
                Mode::In if init.is_none() => Some("no default"),
                Mode::In => None,
                _ if unconstrained => Some("a subtype that is not fully constrained"),
                _ => None,
            };
            if let Some(fault) = fault {
                issues.push(ElabIssue {
                    arena: earena,
                    at: crate::eval::Loc::Expr(subtype_at),
                    code: code::UNASSOCIATED,
                    severity: Severity::Error,
                    message: format!(
                        "port {} of mode {} has no actual in the binding of the component instance and {fault} (LRM 6.5.6.3, 7.3.3)",
                        k.name,
                        super::block::mode_word(mode)
                    ),
                    related: None,
                    more: Vec::new(),
                });
            }
        }
        // An unassociated or open port of mode in takes its default as its
        // effective and driving value (LRM 14.3.5), which must belong to
        // its subtype (14.7.3.4). The default of a connected port, or of a
        // port of another mode, is not evaluated at elaboration.
        if mode == Mode::In
            && unconnected
            && let Some(e) = init
            && let Ok(s) = &sub
            && !open(s)
        {
            ev.global = false;
            let _ = ev.expr_in(e, Some(s)).and_then(|v| ev.convert_to(e, v, s));
        }
        ev.bind_instance(k.clone(), DeclVal::Object(sub.clone()));
        out_ports.push((k.clone(), sub));
    }
    set_place(ev, &mut actuals, 0);
    for i in ev.take_issues() {
        issues.push(ElabIssue::of(earena, i));
    }
    if let Actuals::Map { ev: pev, arena, .. } = &mut actuals {
        for i in pev.take_issues() {
            issues.push(ElabIssue::of(*arena, i));
        }
    }
    Ok(Elaborated {
        generics: out_generics,
        ports: out_ports,
        types: out_types,
        open: out_open,
    })
}

/// Give what `ev` and the evaluator of the actuals evaluate next place
/// `place` of the header.
fn set_place(ev: &mut Ev<'_>, actuals: &mut Actuals<'_, '_>, place: usize) {
    let place = u32::try_from(place).unwrap_or(u32::MAX);
    ev.place = place;
    if let Actuals::Map { ev: pev, .. } = actuals {
        pev.place = place;
    }
}

/// Whether the scalar subtype `a` is compatible with `b`: its range is
/// null, or each of its bounds belongs to `b` (LRM 5.2.1).
fn compatible(a: &crate::eval::subtype::Scalar, b: &crate::eval::subtype::Scalar) -> bool {
    a.range.is_null()
        || (b.range.contains(&a.range.left.value()) && b.range.contains(&a.range.right.value()))
}

/// Report the fault `f` of the parts of a formal, if it is one that no other
/// stage reports, and how evaluation stopped there.
fn faulted(f: parts::Fault, arena: Arena, issues: &mut Vec<ElabIssue>) -> Stop {
    if let Some(message) = f.message {
        issues.push(part_issue(arena, f.at, message));
    }
    f.stop
}

/// The value of the generic `name` of the subtype `sub`, of which `pieces`
/// give the parts: each actual is converted to the subtype of its part (LRM
/// 14.3.3.2).
fn generic_parts(
    pev: &mut Ev<'_>,
    show: &Show<'_>,
    arena: Arena,
    pieces: &[Piece],
    (sub, name): (&Sub, &crate::base::Name),
    issues: &mut Vec<ElabIssue>,
) -> Result<Const, parts::Fault> {
    let mut values = vec![None; pieces.len()];
    pev.global = false;
    let mut leaf = |pev: &mut Ev<'_>, i: usize, p: &Piece, part: &Sub, name: &str| {
        // Typing reports a conversion of a generic and `inertial` in a
        // generic map (LRM 6.5.7.1).
        if p.converted || p.inertial {
            return Err(Stop::Failed);
        }
        if !pev.is_typed(p.actual) {
            return Err(Stop::NotStatic(Why::Typing));
        }
        let v = pev.expr_in(p.actual, Some(part))?;
        let (v, s) = pev.convert_to(p.actual, v, part)?;
        let s = parts::with_ranges_of(show, s, &v, name).map_err(|message| {
            issues.push(part_issue(arena, p.actual, message));
            Stop::Failed
        })?;
        values[i] = Some(v);
        Ok(s)
    };
    let found = parts::cover(pev, show, pieces, sub, ("generic", name), &mut leaf)?;
    let global = pev.global;
    let whole = parts::assemble(found.cover, &found.sub, &mut values)
        .ok_or(Stop::NotStatic(Why::Unsupported))
        .and_then(|v| const_of(v, found.sub, global));
    whole.map_err(|stop| parts::Fault {
        at: pieces[0].at,
        stop,
        message: None,
    })
}

/// The subtype of the port `name` declared with `sub`, of which `pieces`
/// associate the parts, and the checks of LRM 14.3.5 on each of them.
fn port_parts(
    pev: &mut Ev<'_>,
    show: &Show<'_>,
    arena: Arena,
    pieces: &[Piece],
    sub: &Sub,
    (mode, name): (Mode, &crate::base::Name),
    issues: &mut Vec<ElabIssue>,
) -> Result<Sub, parts::Fault> {
    let mut leaf = |pev: &mut Ev<'_>, _: usize, p: &Piece, part: &Sub, name: &str| {
        if p.converted {
            converted_formal(pev, show, arena, part, mode, p, name, issues)
        } else if p.inertial {
            inertial_actual(pev, show, arena, part, p.actual, name, issues)
        } else {
            port_actual(pev, show, arena, part, mode, p.actual, name, issues)
        }
    };
    let found = parts::cover(pev, show, pieces, sub, ("port", name), &mut leaf)?.sub;
    // Where only values without elements are associated.
    if open(&found) {
        return Err(parts::Fault {
            at: pieces[0].at,
            stop: Stop::NotStatic(Why::Unsupported),
            message: None,
        });
    }
    Ok(found)
}

/// The subtype of a port, or a part of one, of the subtype `formal` that goes
/// through an anonymous signal of that subtype (LRM 6.5.6.3): the actual `x`
/// gives only the index ranges it leaves open (5.3.2.2 e 3).
fn inertial_actual(
    pev: &mut Ev<'_>,
    show: &Show<'_>,
    arena: Arena,
    formal: &Sub,
    x: ExprId,
    name: &str,
    issues: &mut Vec<ElabIssue>,
) -> R<Sub> {
    if !open(formal) {
        return Ok(formal.clone());
    }
    if !pev.is_typed(x) {
        return Err(Stop::NotStatic(Why::Typing));
    }
    let actual = match pev.actual_sub(x)? {
        Some(a) => a,
        None => {
            pev.global = false;
            let v = pev.expr_in(x, Some(formal))?;
            let (v, s) = pev.convert_to(x, v, formal)?;
            parts::with_ranges_of(show, s, &v, name).map_err(|message| {
                issues.push(part_issue(arena, x, message));
                Stop::Failed
            })?
        }
    };
    ranged(pev, formal, &actual)
}

/// The subtype `formal` with each index range it leaves open taken from
/// `from`, which gives them all.
fn ranged(ev: &Ev<'_>, formal: &Sub, from: &Sub) -> R<Sub> {
    let s = fill(ev.db(), formal, from);
    if open(&s) {
        return Err(Stop::NotStatic(Why::Unsupported));
    }
    Ok(s)
}

/// The subtype that the conversion `x` of an association gives the index
/// ranges of the formal it is for: that of the type mark, or for a
/// conversion function that of its parameter, in a formal part, or of its
/// result, in an actual part (LRM 5.3.2.2 e 3). None where `x` is no
/// conversion.
fn conversion_sub(ev: &mut Ev<'_>, x: ExprId, formal_part: bool) -> R<Option<Sub>> {
    use crate::infer::Via;
    let Expr::Apply { prefix, .. } = ev.expr_of(x) else {
        return Ok(None);
    };
    let k = match ev.seen_via(x) {
        Some(Via::Conversion) => return ev.indication(prefix).map(Some),
        Some(Via::Overload(ty::Overload::Decl(k))) => k,
        _ => return Ok(None),
    };
    let unknown = Err(Stop::NotStatic(Why::Unsupported));
    if k.instance.is_some() {
        return unknown;
    }
    if formal_part {
        let formals = ev.spec_formals(&k);
        return match formals.as_deref() {
            Some([s]) => Ok(Some(s.clone())),
            _ => unknown,
        };
    }
    let ty::DeclTy::Subprogram(p) = ty::decl_type(ev.db(), ev.project(), &k) else {
        return unknown;
    };
    match p.result.and_then(|r| r.mark).map(|m| ev.decl_value(&m)) {
        Some(DeclVal::Subtype(s)) => s.map(Some),
        _ => unknown,
    }
}

/// Whether the index ranges of `from` can be those of `to`, which it is
/// converted to or from: at every level both have the same index types, or
/// integer ones (LRM 9.3.6).
fn ranges_carry(to: &Sub, from: &Sub) -> bool {
    match (to, from) {
        (Sub::Array(a), Sub::Array(b)) => {
            a.index.len() == b.index.len()
                && a.index.iter().zip(&b.index).all(|(x, y)| {
                    let integer =
                        |s: &crate::eval::subtype::Scalar| matches!(s.kind, crate::eval::Kind::Int);
                    x.ty == y.ty || (integer(x) && integer(y))
                })
                && ranges_carry(&a.element, &b.element)
        }
        (Sub::Array(_), _) | (_, Sub::Array(_)) => false,
        (Sub::Record(a), Sub::Record(b)) => a.ty == b.ty,
        _ => true,
    }
}

/// The subtype of a port, or a part of one, of the subtype `formal` that the
/// formal part of `p` converts: the index ranges it leaves open are those of
/// the parameter of the conversion function or of the type mark (LRM 5.3.2.2
/// e 3), and for one that also reads its actual those that this gives must be
/// the same.
#[allow(clippy::too_many_arguments)]
fn converted_formal(
    pev: &mut Ev<'_>,
    show: &Show<'_>,
    arena: Arena,
    formal: &Sub,
    mode: Mode,
    p: &Piece,
    name: &str,
    issues: &mut Vec<ElabIssue>,
) -> R<Sub> {
    if !open(formal) {
        return Ok(formal.clone());
    }
    let unknown = Err(Stop::NotStatic(Why::Unsupported));
    let Some(from) = conversion_sub(pev, p.at, true)? else {
        return unknown;
    };
    if !ranges_carry(formal, &from) {
        return unknown;
    }
    let Ok(out) = ranged(pev, formal, &from) else {
        let fault = unranged(show, (mode, name), &from, "formal");
        issues.push(part_issue(arena, p.at, fault));
        return Err(Stop::Failed);
    };
    if matches!(mode, Mode::Inout | Mode::Linkage) {
        let actual = match pev.actual_sub(p.actual)? {
            Some(a) => a,
            None => match conversion_sub(pev, p.actual, false)? {
                Some(a) => a,
                None => return unknown,
            },
        };
        let Ok(back) = ranged(pev, formal, &actual) else {
            let fault = unranged(show, (mode, name), &actual, "actual");
            issues.push(part_issue(arena, p.actual, fault));
            return Err(Stop::Failed);
        };
        if !parts::same_ranges(&back, &out) {
            let message = format!(
                "the formal part gives {} port {name} the subtype {} and the actual part the subtype {}, but their index ranges must be the same (LRM 5.3.2.2)",
                mode_word(mode),
                show.sub(&out),
                show.sub(&back)
            );
            issues.push(part_issue(arena, p.at, message));
            return Err(Stop::Failed);
        }
    }
    Ok(out)
}

/// An error of an association of a part or through a conversion.
fn part_issue(arena: Arena, at: ExprId, message: String) -> ElabIssue {
    ElabIssue {
        arena,
        at: crate::eval::Loc::Expr(at),
        code: code::PARTS,
        severity: Severity::Error,
        message,
        related: None,
        more: Vec::new(),
    }
}

/// What to say of a port whose open index ranges the subtype `from` of the
/// conversion in the part `part` leaves open too.
fn unranged(show: &Show<'_>, (mode, name): (Mode, &str), from: &Sub, part: &str) -> String {
    format!(
        "port {name} of mode {} takes the index ranges it leaves open from the conversion in the {part} part, but {} does not give them (LRM 5.3.2.2)",
        mode_word(mode),
        show.sub(from)
    )
}

/// The index ranges that the conversion in the actual part `x` gives the
/// port of the subtype `formal` where the value of its signal is not known
/// (LRM 5.3.2.2 e 3); `stop` where there is none.
fn converted_actual(
    pev: &mut Ev<'_>,
    formal: &Sub,
    mode: Mode,
    x: ExprId,
    stop: Stop,
    open: &mut dyn FnMut(&Sub),
) -> R<Sub> {
    if stop == Stop::Failed || !matches!(mode, Mode::In | Mode::Inout | Mode::Linkage) {
        return Err(stop);
    }
    // One of an expression is an expression, whose value has the ranges.
    if converted_object(pev, x).is_none() {
        return Err(stop);
    }
    match conversion_sub(pev, x, false) {
        Ok(Some(from)) if ranges_carry(formal, &from) => ranged(pev, formal, &from).map_err(|_| {
            open(&from);
            Stop::Failed
        }),
        _ => Err(stop),
    }
}

/// The subtype of the object that the actual part `x` applies a conversion
/// function or a type conversion to; none where it is a name or another
/// expression, as a call with several parameters is (LRM 6.5.7.1).
pub(crate) fn converted_object(pev: &mut Ev<'_>, x: ExprId) -> Option<Sub> {
    use crate::infer::Via;
    let Expr::Apply { args, .. } = pev.expr_of(x) else {
        return None;
    };
    let [
        Assoc {
            formal: None,
            actual: Actual::Expr(operand),
        },
    ] = *args.as_slice()
    else {
        return None;
    };
    let converts = match pev.seen_via(x) {
        Some(Via::Conversion) => true,
        Some(Via::Overload(ty::Overload::Decl(k))) => {
            let p = ty::decl_type(pev.db(), pev.project(), &k);
            matches!(p, ty::DeclTy::Subprogram(p) if p.params.len() == 1)
        }
        _ => false,
    };
    match converts {
        true => pev.actual_sub(operand).ok().flatten(),
        false => None,
    }
}

/// The subtype of a port, or the part `name` of one, associated with the
/// actual `x`, and the checks of LRM 14.3.5 on the association.
#[allow(clippy::too_many_arguments)]
fn port_actual(
    pev: &mut Ev<'_>,
    show: &Show<'_>,
    arena: Arena,
    formal: &Sub,
    mode: Mode,
    x: ExprId,
    name: &str,
    issues: &mut Vec<ElabIssue>,
) -> R<Sub> {
    if !pev.is_typed(x) {
        return if open(formal) {
            Err(Stop::NotStatic(Why::Typing))
        } else {
            Ok(formal.clone())
        };
    }
    let mut report = |message: String, code: &'static str, severity: Severity| {
        issues.push(ElabIssue {
            arena,
            at: crate::eval::Loc::Expr(x),
            code,
            severity,
            message,
            related: None,
            more: Vec::new(),
        });
    };
    match pev.actual_sub(x) {
        // A signal or port, or an element or slice of one.
        Ok(Some(actual)) => signal_actual(show, formal, &actual, mode, name, &mut report),
        // An expression: its value must belong to the formal's subtype,
        // and gives the index ranges of an unconstrained formal.
        Ok(None) => {
            pev.global = false;
            let found = match pev
                .expr_in(x, Some(formal))
                .and_then(|v| pev.convert_to(x, v, formal))
            {
                Ok((v, s)) => parts::with_ranges_of(show, s, &v, name).map_err(|message| {
                    report(message, code::PARTS, Severity::Error);
                    Stop::Failed
                }),
                Err(e) => {
                    if open(formal) {
                        converted_actual(pev, formal, mode, x, e, &mut |from| {
                            let message = unranged(show, (mode, name), from, "actual");
                            report(message, code::PARTS, Severity::Error);
                        })
                    } else {
                        Ok(formal.clone())
                    }
                }
            };
            // A port that also drives the object takes the index ranges of
            // that too, as its formal part has no conversion, and the two
            // must be identical (LRM 5.3.2.2 e 3).
            if open(formal)
                && matches!(mode, Mode::Inout | Mode::Linkage)
                && let Ok(back) = &found
                && let Some(object) = converted_object(pev, x)
            {
                let out = ranged(pev, formal, &object)?;
                if !parts::same_ranges(back, &out) {
                    let message = format!(
                        "the actual part gives {} port {name} the subtype {} and the object it converts the subtype {}, but their index ranges must be the same (LRM 5.3.2.2)",
                        mode_word(mode),
                        show.sub(back),
                        show.sub(&out)
                    );
                    report(message, code::PARTS, Severity::Error);
                    return Err(Stop::Failed);
                }
            }
            found
        }
        Err(e) => {
            if open(formal) {
                Err(e)
            } else {
                Ok(formal.clone())
            }
        }
    }
}

/// The subtype of a port associated in whole with a signal actual of
/// subtype `actual`, and the checks of LRM 14.3.5 on the association, each
/// reported through `report`.
fn signal_actual(
    show: &Show<'_>,
    formal: &Sub,
    actual: &Sub,
    mode: Mode,
    name: &str,
    report: &mut dyn FnMut(String, &'static str, Severity),
) -> R<Sub> {
    // Each index range the port leaves open is that of the object the
    // actual denotes, at every level (LRM 5.3.2.2 e 1, e 3).
    let formal = &fill(show.db(), formal, actual);
    if open(formal) {
        return Err(Stop::NotStatic(Why::Unsupported));
    }
    // LRM 14.3.5 requires a matching element of the actual for each element
    // of the formal.
    if let Some(m) = mismatch(show, formal, actual, true) {
        report(
            format!("the actual of port {name} lacks elements of the port: {m} (LRM 14.3.5)"),
            code::PORT_SHAPE,
            Severity::Error,
        );
    }
    // More elements in the actual are legal: each element of the port is
    // associated with its match (LRM 6.5.7.1), and the rest of the actual
    // is not connected to the port.
    if let Some(m) = mismatch(show, formal, actual, false) {
        report(
            format!(
                "port {name} has fewer elements than its actual: {m} {} not connected to the port (LRM 14.3.5, 6.5.7.1)",
                if m.contains("; index ") { "is" } else { "are" }
            ),
            code::UNCONNECTED_ELEMENTS,
            Severity::Warning,
        );
    }
    // A scalar signal actual: for a port that reads it, the actual's
    // subtype must be compatible with the port's; for a port that drives
    // it, the port's with the actual's.
    if let (Sub::Scalar(f), Sub::Scalar(a)) = (formal, actual) {
        let reads = matches!(mode, Mode::In | Mode::Inout);
        let drives = matches!(mode, Mode::Out | Mode::Inout | Mode::Buffer);
        if reads && !compatible(a, f) {
            report(
                format!(
                    "the actual's subtype {} is incompatible with the subtype {} of {} port {name} (LRM 14.3.5, 5.2.1)",
                    show.sub(actual),
                    show.sub(formal),
                    mode_word(mode)
                ),
                code::PORT_SUBTYPE,
                Severity::Error,
            );
        } else if drives && !compatible(f, a) {
            report(
                format!(
                    "the subtype {} of {} port {name} is incompatible with the actual's subtype {} (LRM 14.3.5, 5.2.1)",
                    show.sub(formal),
                    mode_word(mode),
                    show.sub(actual)
                ),
                code::PORT_SUBTYPE,
                Severity::Error,
            );
        }
    }
    Ok(formal.clone())
}

/// The package the actual of a generic package names: that of the map,
/// where the map is, or that of the local generic package of a component;
/// and what its generic types and subprograms denote as they are seen through the generic
/// package `k`. No package where it is not known, or is no instance of the
/// package that `k` names (LRM 6.5.7.2), which typing reports.
#[allow(clippy::type_complexity)]
fn package_actual(
    db: &dyn Db,
    project: Project,
    k: &DeclKey,
    slot: &Slot,
    actuals: &mut Actuals<'_, '_>,
    worker: &Ev<'_>,
) -> Option<(Option<PackageActual>, Names)> {
    let names = |site: &Container, scope: Option<&Arc<TypeScope>>, subs: &_| {
        super::typed::package_names(db, project, k, site, scope, subs, worker)
    };
    match (slot, actuals) {
        (Slot::Whole(x), Actuals::Map { ev, res, scope, .. }) => match res.get(x)? {
            Res::Def(def) => {
                let c = crate::resolve::container_of(db, project, def)?;
                if !super::typed::instance_for(db, project, k, &c) {
                    return Some((None, Names::default()));
                }
                Some((ev.passed_package(&c), names(&c, scope.types, scope.subs)))
            }
            _ => None,
        },
        (Slot::Local(i), Actuals::Bound { locals, .. }) => {
            let local = locals.generics.get(*i)?;
            match &local.generic {
                Some(Generic::Package(p)) => {
                    if let Some(n) = &local.names {
                        return Some((Some(p.clone()), n.clone()));
                    }
                    let site = Container::Decl(local.key.clone());
                    if !super::typed::instance_for(db, project, k, &site) {
                        return Some((None, Names::default()));
                    }
                    // The scope of the component names those of its packages.
                    let none = FastMap::default();
                    let names = names(&site, locals.types.as_ref(), &none);
                    Some((Some(p.clone()), names))
                }
                Some(Generic::Other) => Some((None, local.names.clone()?)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The subprogram the generic subprogram `k` denotes by its default
/// subprogram name (LRM 6.5.4), read where it is declared: after the
/// generics `before`, where generics denote `names`.
fn default_subprogram(
    db: &dyn Db,
    project: Project,
    k: &DeclKey,
    before: &[(DeclKey, Generic)],
    names: &Names,
) -> Option<SubActual> {
    let typed = crate::infer::infer_arena(db, project, k.arena);
    let (_, o) = typed.default_subprograms.iter().find(|(d, _)| d == k)?;
    let subs = before
        .iter()
        .filter_map(|(k, g)| match g {
            Generic::Subprogram(s) => Some((k.clone(), s.clone())),
            _ => None,
        })
        .collect();
    let types = TypeScope::new(names.clone(), None);
    super::typed::denoted(db, project, o, types.as_ref(), &subs, &|_, _| {})
}

/// The subtype the actual of a generic type denotes, how it is resolved
/// and how typing names it: from an actual subtype indication of the map,
/// evaluated in the enclosing block, or from the local generic type of a
/// component. None where typing names none, as for a type mark in
/// parentheses, whatever evaluation makes of it: an actual denotes a subtype
/// to every stage or to none.
fn type_actual(
    db: &dyn Db,
    project: Project,
    slot: &Slot,
    actuals: &mut Actuals<'_, '_>,
) -> Option<(Sub, super::drivers::Res, TypeActual)> {
    match (slot, actuals) {
        (
            Slot::Whole(x),
            Actuals::Map {
                ev,
                arena,
                exprs,
                res,
                types,
                scope,
                ..
            },
        ) => {
            let sub = ev.indication(*x).ok()?;
            let named = crate::ty::type_actual(db, project, *arena, *x).0?;
            let named = super::typed::type_actual(db, named, scope.types);
            let r = super::drivers::actual_resolution(db, project, types, exprs, res, *x);
            Some((sub, r, named))
        }
        (Slot::Local(i), Actuals::Bound { locals, .. }) => {
            match &locals.generics.get(*i)?.generic {
                Some(Generic::Type { sub, res }) => {
                    let named = locals.types.as_ref()?.get(&locals.generics[*i].key)?;
                    Some((sub.clone(), res.clone(), named.clone()))
                }
                _ => None,
            }
        }
        _ => None,
    }
}
