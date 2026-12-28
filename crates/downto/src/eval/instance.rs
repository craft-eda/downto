//! Evaluation through instances of generic packages and subprograms (LRM
//! 1076-2008 4.4, 4.9, 6.5.6.2, 6.5.7.2).
//!
//! An instance has the declarations of its uninstantiated package or
//! subprogram, and in it each formal generic denotes what the generic map
//! associates with it (LRM 4.4, 4.9). Evaluation does not copy the
//! uninstantiated unit. A declaration of an instance is evaluated in the
//! arena of the uninstantiated declaration under a *scope*: the instance,
//! which says what each formal generic denotes there.
//!
//! - [`instance_info`] is one query per instantiation, keyed by the
//!   instantiation (a package instance unit, or a package, interface
//!   package or subprogram instance declaration). It evaluates the actual
//!   of each formal generic constant, or its default (LRM 6.5.6.2),
//!   converted to the formal's subtype, the subtype of each generic type's
//!   actual, and records the subprogram and package each generic
//!   subprogram and generic package denotes (LRM 6.5.6.2, 6.5.7.2). It
//!   reads the instantiation's own arena and the uninstantiated unit, so
//!   an edit of the actuals of another instance only re-runs this query
//!   for that instance, whose unchanged result leaves everything else
//!   reused.
//! - [`instance_values`] is one query per instance and arena of the
//!   uninstantiated package (its declaration, or its body). A declaration
//!   whose value in the uninstantiated package does not wait for a generic
//!   keeps that value; the others are evaluated with the generics of the
//!   instance.
//! - A body is lowered once by [`crate::ir::ir_body`], whatever instance
//!   calls it: lowering reads no values. Each frame of the interpreter
//!   runs under the scope of the instance its subprogram belongs to, and
//!   the names of the uninstantiated package and the declarations of its
//!   body denote those of that instance there.
//!
//! A formal generic constant of an instance is locally static when its
//! declared subtype is locally static and its actual is a locally static
//! expression (LRM 9.4.2 c); otherwise it is globally static (9.4.3 c).
//! A formal left unassociated, or associated with `open`, has no
//! associated actual (LRM 6.5.7.2), so it is globally static even when its
//! default is locally static.
use super::direct::{Cx, Ev, Own, Slot};
use super::order::{self, Step};
use super::{ArenaValues, Const, DeclVal, Issue, Loc, Stop, Why, arena_values, needs_instance};
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project};
use crate::hir::{
    self, Actual as HirActual, DeclData, DeclId, DeclKind, ExprId, RegionId, SubprogramForm,
};
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, RegionSeg, Res, table_query};
use crate::ty::{
    self, Associated, Overload, Shape, Ty, Uninstantiated, association, decl_kind, generic_map,
    shape, unknown_formal,
};
use std::rc::Rc;
use std::sync::Arc;

type R<T> = Result<T, Stop>;

/// What an instantiation gives its formal generics.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub(crate) struct InstanceInfo {
    /// None when the instantiation names no uninstantiated package or
    /// subprogram that evaluation follows: its declarations are deferred.
    pub shape: Option<Shape>,
    /// The value of each formal generic constant and the subtype of each
    /// generic type, by declaration of the uninstantiated arena.
    pub values: Vec<(DeclId, DeclVal)>,
    /// The subprogram each generic subprogram denotes, named where the
    /// instantiation is (LRM 6.5.6.2).
    pub subprograms: Vec<(DeclKey, Overload)>,
    /// The instance each generic package denotes (LRM 6.5.5).
    pub packages: Vec<(DeclKey, Container)>,
    /// The instance the instantiation itself is seen through, when it is
    /// declared in an uninstantiated package: its actuals are evaluated
    /// under that instance.
    pub outer: Option<Container>,
    /// The instance the uninstantiated package or subprogram is seen
    /// through, when the instantiation names it through one (LRM 4.9).
    pub within: Option<Container>,
    /// Failures of the actuals and defaults, at expressions of `site`.
    pub issues: Vec<Issue>,
    /// The arena of the instantiation, and the name of the uninstantiated
    /// unit in it, where failures inside the instance are reported.
    pub site: Option<(Arena, ExprId)>,
    /// For an instance of a subprogram whose body completes a separate
    /// declaration, each generic the body declares again with the generic
    /// of the declaration it stands for (LRM 4.10).
    pub renamed: Vec<(DeclKey, DeclKey)>,
    /// Why the instances it is one of have no end, when they have none: it
    /// has no shape then.
    pub endless: Option<Arc<str>>,
    /// Whether it, or an instance it is seen through, lies in a unit that
    /// depends on itself (LRM 13.5): it has no shape then.
    pub cyclic: bool,
    /// Whether the evaluation of its generics leads back to them, as through
    /// the body of a function an actual calls: it has no shape then, and
    /// elaboration gives it its values ([`unknown_info`]).
    pub recursive: bool,
}

pub(crate) fn instance_info(db: &dyn Db, project: Project, site: Container) -> Arc<InstanceInfo> {
    order::before(db, project, || Step::Info(site.clone()));
    instance_info_query(db, project, site)
}

#[salsa::tracked(returns(clone), cycle_result = info_cycle)]
pub(crate) fn instance_info_query(
    db: &dyn Db,
    project: Project,
    site: Container,
) -> Arc<InstanceInfo> {
    db.note_execution("instance_info");
    let _active = order::Active::enter(Step::Info(site.clone()));
    let out = Arc::new(info(db, project, &site).unwrap_or_default());
    order::evaluated(db, Step::Info(site));
    out
}

fn info_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    site: Container,
) -> Arc<InstanceInfo> {
    // Packages can wait for each other through the bodies of functions, and
    // the elaboration of the libraries then gives the values. No other
    // instance leads back to itself.
    db.note_execution(if super::packages::library_level(db, &site) {
        "library instance on a cycle"
    } else {
        "instance info cycle"
    });
    Arc::new(InstanceInfo {
        recursive: true,
        ..InstanceInfo::default()
    })
}

/// What an instantiation gives the generics of the instance `site` apart
/// from the values of its actuals, which elaboration finds.
pub(super) fn unknown_info(
    db: &dyn Db,
    project: Project,
    site: &Container,
) -> Option<InstanceInfo> {
    let types = ty::instance_types(db, project, site.clone());
    let (mut out, _) = outline(db, project, site, &types)?;
    if let Some(shape) = &out.shape {
        out.values = unknown_generics(db, shape, &types, Why::Parts);
    }
    Some(out)
}

/// The generics of the instance of `shape`, each without a value for the
/// reason `why`.
fn unknown_generics(
    db: &dyn Db,
    shape: &Shape,
    types: &ty::InstanceTypes,
    why: Why,
) -> Vec<(DeclId, DeclVal)> {
    let (file, ast, key) = crate::infer::split(shape.spec);
    let table = table_query(db, file, ast, key);
    let unknown = Stop::NotStatic(why);
    types
        .formals
        .iter()
        .filter_map(|f| {
            let v = match f.kind {
                DeclKind::InterfaceType => DeclVal::Subtype(Err(unknown)),
                _ => DeclVal::Constant(Err(unknown)),
            };
            Some((table.find(&f.key)?, v))
        })
        .collect()
}

/// The generic map of an instantiation, with where it is.
type Mapped = Option<(Arena, ExprId, Vec<hir::Assoc>)>;

/// The instance `site` with no value of a generic, and its generic map,
/// where evaluation follows it.
fn outline(
    db: &dyn Db,
    project: Project,
    site: &Container,
    types: &ty::InstanceTypes,
) -> Option<(InstanceInfo, Mapped)> {
    // A unit that depends on itself (LRM 13.5, reported as DT0211) gives
    // its instances no values: evaluating them would need themselves.
    let (unit, outer) = match site {
        Container::Decl(k) => (
            k.arena.unit(),
            k.instance.as_ref().map(|i| i.container.clone()),
        ),
        Container::Unit(u) => (*u, None),
    };
    if crate::resolve::depends_on_itself(db, project, unit)
        || outer
            .as_ref()
            .is_some_and(|o| instance_info(db, project, o.clone()).cyclic)
    {
        let cyclic = InstanceInfo {
            cyclic: true,
            ..InstanceInfo::default()
        };
        return Some((cyclic, None));
    }
    let of = types.of.clone()?;
    let shape = shape(db, project, site, &of)?;
    // Instances without end have no values either.
    let without_end = endless(db, project, site, &of);
    if without_end.is_some() {
        let endless = InstanceInfo {
            endless: without_end,
            ..InstanceInfo::default()
        };
        return Some((endless, None));
    }
    // The instance the uninstantiated unit is seen through, when it is
    // named through one: its code sees the declarations of that instance.
    let within = within_query(db, project, site.clone());
    let packages: Vec<(DeclKey, Container)> = types
        .actuals
        .iter()
        .filter_map(|(k, a)| match a {
            ty::Actual::Package(c) => Some((k.clone(), c.clone())),
            ty::Actual::Type(_) => None,
        })
        .collect();
    let interface = matches!(
        site,
        Container::Decl(k) if matches!(decl_kind(db, k), Some(DeclKind::InterfacePackage { .. }))
    );
    let mapped = if interface {
        None
    } else {
        generic_map(db, site)
    };
    let site_arena = mapped.as_ref().map(|(a, n, _)| (*a, *n));
    let subprograms = match &mapped {
        Some((arena, ..)) => crate::infer::infer_arena(db, project, *arena)
            .generic_subprograms
            .iter()
            .filter(|(c, ..)| {
                // The recorded site is the instantiation as declared.
                match (c, site) {
                    (Container::Decl(a), Container::Decl(b)) => *a == b.uninstantiated(),
                    _ => c == site,
                }
            })
            .map(|(_, f, o)| (f.clone(), o.clone()))
            .collect(),
        None => Vec::new(),
    };
    let out = InstanceInfo {
        shape: Some(shape.clone()),
        values: Vec::new(),
        subprograms,
        packages,
        outer: outer.clone(),
        within,
        issues: Vec::new(),
        site: site_arena,
        renamed: shape
            .subprogram
            .as_ref()
            .map(|k| crate::ir::body_generics(db, project, k))
            .unwrap_or_default(),
        endless: None,
        cyclic: false,
        recursive: false,
    };
    Some((out, mapped))
}

/// The instance that the uninstantiated unit of `site` is seen through, where
/// the instantiation names it through one.
#[salsa::tracked(returns(clone), cycle_result = no_within)]
pub(crate) fn within_query(db: &dyn Db, project: Project, site: Container) -> Option<Container> {
    let types = ty::instance_types(db, project, site.clone());
    let k = match types.of.as_ref()? {
        Uninstantiated::Subprogram(k) | Uninstantiated::Package(Container::Decl(k)) => k,
        Uninstantiated::Package(Container::Unit(_)) => return None,
    };
    k.instance.as_ref()?;
    let seen = declaring(db, project, k, outer_of(&site));
    seen.map(|i| i.container.clone())
}

fn no_within(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _site: Container,
) -> Option<Container> {
    None
}

/// The uninstantiated package that `c` is an instance of. None for a generic
/// package, which is an instance declared elsewhere.
pub(crate) fn package_of(db: &dyn Db, project: Project, c: &Container) -> Option<Container> {
    if let Container::Decl(k) = c
        && matches!(
            decl_kind(db, &k.uninstantiated()),
            Some(DeclKind::InterfacePackage { .. })
        )
    {
        return None;
    }
    match ty::instance_types(db, project, c.clone()).of.as_ref()? {
        Uninstantiated::Package(Container::Decl(k)) => Some(Container::Decl(k.uninstantiated())),
        Uninstantiated::Package(unit) => Some(unit.clone()),
        Uninstantiated::Subprogram(_) => None,
    }
}

/// The instance that `c` is declared in.
fn outer_of(c: &Container) -> Option<&Container> {
    match c {
        Container::Decl(k) => k.instance.as_ref().map(|i| &i.container),
        Container::Unit(_) => None,
    }
}

/// The innermost instance that both `c` and `outer` are or are seen through.
/// Both are followed in turn, so that the work does not depend on how deep
/// that instance is.
fn common<'a>(
    db: &dyn Db,
    c: &'a Container,
    outer: Option<&'a Container>,
) -> Option<&'a Container> {
    let mut ways = [Some(c), outer];
    let mut met: [FastSet<&Container>; 2] = Default::default();
    let mut links = 0;
    let mut found = None;
    // Where `c` ends without a common one, so does the search.
    while ways[0].is_some() && found.is_none() {
        for i in 0..2 {
            let Some(c) = ways[i] else {
                continue;
            };
            links += 1;
            if found.is_none() && met[1 - i].contains(c) {
                found = Some(c);
            }
            met[i].insert(c);
            ways[i] = outer_of(c);
        }
    }
    db.note_steps("instances around", links);
    found
}

/// The instance that `k` is seen through, for a name written in the instance
/// `outer`, with those it is seen through in turn. Typing does not relate the
/// body of a package to its declaration: what is declared there and named in
/// the body is then seen through no instance, or through one further out whose
/// package does not declare it, and not through the one of the body (LRM 4.9).
fn declaring(
    db: &dyn Db,
    project: Project,
    k: &DeclKey,
    outer: Option<&Container>,
) -> Option<Arc<Instance>> {
    // What `outer` itself is seen through is known.
    let within = k.instance.as_ref().map(|i| &i.container);
    let common = within.and_then(|c| common(db, c, outer));
    let known = |k: &DeclKey| {
        let i = k.instance.as_ref();
        i.is_some_and(|i| Some(&i.container) == common || matches!(i.container, Container::Unit(_)))
    };
    let mut names = Vec::new();
    for k in super::packages::around(k) {
        names.push(k);
        if known(k) {
            break;
        }
    }
    db.note_steps("instances around", names.len());
    let mut last: Option<(&DeclKey, Option<Arc<Instance>>)> = None;
    for k in names.into_iter().rev() {
        let named = match (&k.instance, last) {
            (Some(i), Some((of, seen))) if seen != of.instance => {
                let container = Container::Decl(DeclKey {
                    instance: seen,
                    ..of.clone()
                });
                Some(Arc::new(Instance::new(container, i.depth)))
            }
            (i, _) => i.clone(),
        };
        last = Some((k, seen_through(db, project, k, named, outer)));
    }
    last?.1
}

/// [`declaring`] for `k` alone, which typing sees through `named`.
fn seen_through(
    db: &dyn Db,
    project: Project,
    k: &DeclKey,
    named: Option<Arc<Instance>>,
    outer: Option<&Container>,
) -> Option<Arc<Instance>> {
    let k = &k.uninstantiated();
    let shape_of = |c: &Container| {
        let types = ty::instance_types(db, project, c.clone());
        shape(db, project, c, types.of.as_ref()?)
    };
    let known = match &named {
        // Its package declares `k`, and no generic package in it does.
        Some(i) => shape_of(&i.container).is_some_and(|s| {
            let (file, ast, key) = crate::infer::split(k.arena);
            let d = table_query(db, file, ast, key).find(k);
            let nested = |d: DeclId| InNested::new(db, project, k.arena, &s).has(d.0 as usize);
            s.inside(k) && d.is_some_and(|d| !nested(d))
        }),
        None => !super::instances::in_uninstantiated(db, project, k),
    };
    if known {
        return named;
    }
    // The instances whose declarations the code of `outer` sees, from the
    // innermost. One that is not among them is the one that is meant.
    let mut found = None;
    let mut next = outer.cloned();
    while let Some(c) = next {
        if named.as_ref().is_some_and(|n| n.container == c) {
            return found.or(named);
        }
        let shape = shape_of(&c);
        // The code of a library package sees nothing around the instance.
        let library =
            (shape.as_ref()).is_some_and(|s| s.prefix.is_empty() && s.subprogram.is_none());
        if found.is_none() {
            found = shape.filter(|s| s.inside(k)).map(|s| s.inst);
        }
        next = within_query(db, project, c.clone())
            .or_else(|| outer_of(&c).filter(|_| !library).cloned());
    }
    named.or(found)
}

fn info(db: &dyn Db, project: Project, site: &Container) -> Option<InstanceInfo> {
    let types = ty::instance_types(db, project, site.clone());
    let (mut out, mapped) = outline(db, project, site, &types)?;
    let Some(shape) = out.shape.clone() else {
        return Some(out);
    };
    let outer = out.outer.clone();
    // The generics of an interface package, or of an instantiation that
    // evaluation does not follow, are unknown.
    let Some((arena, name, map)) = mapped else {
        out.values = unknown_generics(db, &shape, &types, Why::Generic);
        return Some(out);
    };
    let mut at = actuals_evaluator(db, project, arena, outer.as_ref());
    at.apart = apart(site);
    if unknown_formal(|f| at.cx.formal_of(f), &map) {
        out.subprograms.clear();
        out.values = unknown_generics(db, &shape, &types, Why::Typing);
        return Some(out);
    }
    // The evaluator of the instantiation's arena, for the actuals, and the
    // evaluator of the uninstantiated declarations, for the formals'
    // subtypes and the defaults, which may read the generics before them.
    let provisional = Arc::new(out.clone());
    let cx = Rc::new(Cx::new(db, project, shape.spec));
    let n = cx.tree().decls.len();
    let mut ev = Ev::with_cx(db, project, cx, Own::Lazy(vec![Slot::Todo; n]));
    ev.global_subtypes = vec![false; n];
    ev.apart = apart(site);
    if ev.apart.is_some() {
        ev.elaborate_inside(&shape);
    }
    let parent = ev.parent_scope(&provisional);
    let root = ev.inst.register(site.clone(), provisional, parent, None);
    ev.inst.root = root;
    ev.inst.cur = root;
    ev.give_enclosing();
    let at_cx = at.cx.clone();
    for (i, f) in types.formals.iter().enumerate() {
        let Some(d) = ev.root_cx.table_find(&f.key) else {
            continue;
        };
        let (actual, parts) = match association(|f| at_cx.formal_of(f), &map, i, &f.key) {
            Associated::Whole(a) => (Some(a), false),
            Associated::Parts => (None, true),
            Associated::Default => (None, false),
        };
        let v = match f.kind {
            DeclKind::InterfaceType => match actual {
                Some(HirActual::Expr(x)) => DeclVal::Subtype(at.indication(*x)),
                _ => DeclVal::Subtype(Err(Stop::NotStatic(Why::Typing))),
            },
            DeclKind::InterfaceObject { .. } => {
                let (subtype, default) = match ev.decl_data(d) {
                    Some(DeclData::Object { subtype, init }) => (subtype, init),
                    _ => continue,
                };
                ev.global = false;
                let sub = ev.indication(subtype);
                let sub_global = ev.global;
                let value = match (sub, actual) {
                    (Err(s), _) => Err(s),
                    // A formal whose subtype is not fully constrained takes
                    // its constraints from its actual (LRM 6.5.6.2); it is
                    // neither locally nor globally static by LRM 9.4.2 c and
                    // 9.4.3 c, which ask for a static subtype.
                    (Ok(sub), _) if !closed(&sub) => Err(Stop::NotStatic(Why::Generic)),
                    (Ok(sub), Some(HirActual::Expr(x))) => {
                        at.global = false;
                        let r = at
                            .expr_in(*x, Some(&sub))
                            .and_then(|v| at.convert_to(*x, v, &sub));
                        r.map(|(value, sub)| Const {
                            value,
                            sub,
                            global: at.global || sub_global,
                        })
                    }
                    // The actuals of its elements are not put together.
                    (Ok(_), None) if parts => Err(Stop::NotStatic(Why::Typing)),
                    // No actual: the default (LRM 6.5.6.2). An unassociated
                    // formal has no associated actual (LRM 6.5.7.2), so it
                    // is globally static (LRM 9.4.3 c).
                    (Ok(sub), _) => match default {
                        Some(x) => ev
                            .expr_in(x, Some(&sub))
                            .and_then(|v| ev.convert_to(x, v, &sub))
                            .map(|(value, sub)| Const {
                                value,
                                sub,
                                global: true,
                            }),
                        None => Err(Stop::NotStatic(Why::Typing)),
                    },
                };
                super::direct::kept(DeclVal::Constant(value))
            }
            _ => continue,
        };
        ev.set_own(d, v.clone());
        out.values.push((d, v));
    }
    out.issues = std::mem::take(&mut at.issues);
    // A default that fails is reported at the instantiation, with a note
    // at the default.
    for issue in std::mem::take(&mut ev.issues) {
        out.issues.push(Issue {
            expr: name,
            related: issue.related.or(Some((shape.spec, Loc::Expr(issue.expr)))),
            ..issue
        });
    }
    Some(out)
}

/// What a report of [`Why::Endless`] says of the instances.
pub(super) const ENDLESS: &str = "so the instances have no end (LRM 4.9)";

/// Why the instance `site` of `of` is one of instances without end, if it
/// is: it is declared in an instance of a package that instances of `of`
/// lead to again, or it is declared in or named through such an instance.
/// The text of a package that leads to an instance of itself has no
/// equivalent of finite size, whatever the actuals are (LRM 4.9). The
/// outermost instance has values, those declared in it that lead back have
/// none: following them to the first repetition would take a time
/// exponential in the number of packages.
fn endless(
    db: &dyn Db,
    project: Project,
    site: &Container,
    of: &Uninstantiated,
) -> Option<Arc<str>> {
    // One named through such an instance has no values either.
    let named = match of {
        Uninstantiated::Subprogram(k) | Uninstantiated::Package(Container::Decl(k)) => {
            k.instance.as_ref()
        }
        Uninstantiated::Package(Container::Unit(_)) => None,
    };
    let declared = match site {
        Container::Decl(k) => k.instance.as_ref(),
        Container::Unit(_) => None,
    };
    for j in declared.into_iter().chain(named) {
        let info = instance_info(db, project, j.container.clone());
        if info.endless.is_some() {
            return info.endless.clone();
        }
    }
    let (Container::Decl(k), Some(j)) = (site, declared) else {
        return None;
    };
    let outer = &j.container;
    // A generic package is an instance declared elsewhere.
    if matches!(decl_kind(db, k), Some(DeclKind::InterfacePackage { .. })) {
        return None;
    }
    let Uninstantiated::Package(p) = of else {
        return None;
    };
    let types = ty::instance_types(db, project, outer.clone());
    let Some(Uninstantiated::Package(around)) = &types.of else {
        return None;
    };
    leads_to(db, project, p, around).map(|way| {
        let around = package_name(db, around);
        let ib = &k.name;
        if way.is_empty() {
            format!("{ib} is an instance of {around} declared in an instance of {around}").into()
        } else {
            format!(
                "{ib} is declared in an instance of {around} and leads to another one by way of \
                 {way}"
            )
            .into()
        }
    })
}

/// [`leads_to_query`] of the packages `p` and `around`, of which an instance
/// of `around` holds one of `p`. Packages of two library units that are on no
/// common cycle of units that hold instances of each other need no search.
pub(super) fn leads_to(
    db: &dyn Db,
    project: Project,
    p: &Container,
    around: &Container,
) -> Option<Arc<str>> {
    let unit = |c: &Container| match c {
        Container::Unit(u) => *u,
        Container::Decl(k) => k.arena.unit(),
    };
    let (a, b) = (unit(p), unit(around));
    if a != b {
        let cycles = crate::resolve::holding_cycles_query(db, project);
        if !cycles.get(&a).is_some_and(|i| cycles.get(&b) == Some(i)) {
            return None;
        }
    }
    leads_to_query(db, project, uninstantiated(p), uninstantiated(around))
}

fn uninstantiated(c: &Container) -> Container {
    match c {
        Container::Decl(k) => Container::Decl(k.uninstantiated()),
        Container::Unit(_) => c.clone(),
    }
}

fn package_name(db: &dyn Db, c: &Container) -> String {
    match c {
        Container::Decl(k) => k.name.to_string(),
        Container::Unit(u) => crate::resolve::unit_id(db, *u)
            .map(|i| i.primary.to_string())
            .unwrap_or_default(),
    }
}

/// The names of the instances by way of which an instance of the package
/// `from` holds one of the package `to`, the fewest: an empty text when they
/// are the same package, None when it holds none.
#[salsa::tracked(returns(clone))]
pub(crate) fn leads_to_query(
    db: &dyn Db,
    project: Project,
    from: Container,
    to: Container,
) -> Option<Arc<str>> {
    // Each package reached, with the instance that led to it and the
    // package that declares that one.
    let mut met: Vec<(Container, Option<(crate::base::Name, usize)>)> = vec![(from.clone(), None)];
    let mut seen: crate::base::FastSet<Container> = std::iter::once(from).collect();
    let mut at = 0;
    while at < met.len() {
        if met[at].0 == to {
            let mut way = Vec::new();
            let mut i = at;
            while let Some((name, before)) = &met[i].1 {
                way.push(name.to_string());
                i = *before;
            }
            way.reverse();
            return Some(way.join(", ").into());
        }
        for (name, p) in held_instances_query(db, project, met[at].0.clone()).iter() {
            if seen.insert(p.clone()) {
                met.push((p.clone(), Some((name.clone(), at))));
            }
        }
        at += 1;
    }
    None
}

/// The package instances an instance of the package `package` holds: those
/// its declaration and its body declare, each with its uninstantiated
/// package. Those of a generic package declared there are held by its
/// instances only.
#[salsa::tracked(returns(clone))]
pub(crate) fn held_instances_query(
    db: &dyn Db,
    project: Project,
    package: Container,
) -> Arc<[(crate::base::Name, Container)]> {
    let of = Uninstantiated::Package(package.clone());
    let Some(shape) = shape(db, project, &package, &of) else {
        return Arc::from([]);
    };
    let mut out = Vec::new();
    for arena in std::iter::once(shape.spec).chain(shape.body) {
        let (file, ast, key) = crate::infer::split(arena);
        let tree = crate::resolve::arena_tree(db, arena);
        if !tree
            .decls
            .iter()
            .any(|d| d.kind == DeclKind::PackageInstance)
        {
            continue;
        }
        let table = table_query(db, file, ast, key);
        let nested = InNested::new(db, project, arena, &shape);
        for (i, d) in tree.decls.iter().enumerate() {
            if d.kind != DeclKind::PackageInstance || nested.has(i) {
                continue;
            }
            let Some(k) = table.key(DeclId(i as u32)).filter(|k| shape.inside(k)) else {
                continue;
            };
            let types = ty::instance_types(db, project, Container::Decl(k.clone()));
            if let Some(Uninstantiated::Package(p)) = &types.of {
                out.push((k.name.clone(), uninstantiated(p)));
            }
        }
    }
    Arc::from(out)
}

/// The declarations of an arena that belong to a generic package declared
/// in the package of an instance. The elaboration of the instance only makes
/// the name of that package available: its declarations are elaborated with
/// its own instances (LRM 14.4.2.9).
pub(super) struct InNested {
    depths: Arc<[u32]>,
    own: u32,
}

impl InNested {
    pub(super) fn new(db: &dyn Db, project: Project, arena: Arena, shape: &Shape) -> Self {
        // The body of a package of a declarative part has a region of its
        // own, which may be in the arena of the declaration.
        let own = shape.prefix.len();
        let own = shape.below.as_ref().map_or(own, |b| own.max(b.len()));
        Self {
            own: own as u32,
            ..Self::of(db, project, arena)
        }
    }

    /// Those of any generic package declared in `arena`.
    pub(super) fn of(db: &dyn Db, project: Project, arena: Arena) -> Self {
        let (file, ast, key) = crate::infer::split(arena);
        Self {
            depths: generic_depths_query(db, project, file, ast, key),
            own: 0,
        }
    }

    /// The length of the region path of the innermost such package around
    /// the declaration `i`.
    pub(super) fn depth(&self, i: usize) -> usize {
        self.depths.get(i).map_or(0, |&d| d as usize)
    }

    pub(super) fn has(&self, i: usize) -> bool {
        self.depths.get(i).is_some_and(|&d| d > self.own)
    }
}

/// Per declaration of an arena, the length of the region path of the
/// innermost generic package declared there whose declaration or body holds
/// it, or 0; empty without such packages.
#[salsa::tracked(returns(clone))]
pub(crate) fn generic_depths_query(
    db: &dyn Db,
    project: Project,
    file: crate::db::SourceFile,
    ast: crate::index::FileAstId,
    key: Option<crate::hir::BodyKey>,
) -> Arc<[u32]> {
    let arena = crate::infer::join(file, ast, key);
    let tree = crate::resolve::arena_tree(db, arena);
    // The body of one may be in the unit of the body around the package.
    let bodies = crate::resolve::package_bodies_in_query(db, project, file, ast, key);
    let generic = |i: usize| {
        matches!(tree.decls[i].kind, DeclKind::Package { generic: true })
            || bodies.generic.contains(&DeclId(i as u32))
    };
    if !(0..tree.decls.len()).any(generic) {
        return Arc::from([]);
    }
    let table = table_query(db, file, ast, key);
    // By their regions, as a package that lost its name to a syntax error has
    // no key, and its declarations are elaborated no more than those of others.
    let path = |r: RegionId| Some(&table.region_paths.get(r.0 as usize)?[..]);
    let paths: crate::base::FastSet<&[RegionSeg]> = (0..tree.decls.len())
        .filter(|&i| generic(i))
        .filter_map(|i| path(tree.decls[i].region?))
        .collect();
    (0..tree.decls.len())
        .map(|i| {
            let region = table.at.get(i).and_then(|(r, _)| path(*r));
            let region = region.unwrap_or_default();
            (1..=region.len())
                .rev()
                .find(|&n| paths.contains(&region[..n]))
                .unwrap_or(0) as u32
        })
        .collect()
}

/// The evaluator of the actuals of an instantiation written in `arena`.
/// When the instantiation is declared in an uninstantiated package and is
/// seen through an instance `outer` of it, its actuals are evaluated in
/// that instance (LRM 4.9): the formals of `outer` have their actuals, and
/// the other declarations of the package are evaluated here as the
/// actuals read them, so that the evaluation of the instance's
/// declarations, which may read this instantiation, is not waited on.
fn actuals_evaluator<'a>(
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    outer: Option<&Container>,
) -> Ev<'a> {
    let Some(o) = outer else {
        return Ev::lazy(db, project, arena);
    };
    let info = instance_info(db, project, o.clone());
    let within = info
        .shape
        .as_ref()
        .is_some_and(|s| s.spec == arena || s.body == Some(arena));
    if !within {
        let mut at = Ev::lazy(db, project, arena);
        at.inst.cur = at.scope_id(o).unwrap_or(0);
        return at;
    }
    let cx = Rc::new(Cx::new(db, project, arena));
    let n = cx.tree().decls.len();
    let given = |d: DeclId| {
        info.values
            .iter()
            .find(|(x, _)| *x == d)
            .filter(|_| info.shape.as_ref().is_some_and(|s| s.spec == arena))
            .map(|(_, v)| v.clone())
    };
    let slots = (0..n)
        .map(|i| given(DeclId(i as u32)).map_or(Slot::Todo, Slot::Done))
        .collect();
    let mut at = Ev::with_cx(db, project, cx, Own::Lazy(slots));
    at.global_subtypes = vec![false; n];
    let parent = at.parent_scope(&info);
    let root = at.inst.register(o.clone(), info.clone(), parent, None);
    at.inst.root = root;
    at.inst.cur = root;
    at.give_enclosing();
    at
}

/// Whether the instantiation `site` is declared in a subprogram body.
pub(super) fn subprogram_site(site: &Container) -> bool {
    matches!(site, Container::Decl(k)
        if matches!(k.arena, Arena::Body(hir::BodyId::Subprogram(..))))
}

/// The design unit whose arenas an evaluator of the instance `site` reads
/// one declaration at a time (see [`Ev::apart`]).
fn apart(site: &Container) -> Option<crate::index::UnitSource> {
    match site {
        Container::Decl(k) if subprogram_site(site) => Some(k.arena.unit()),
        _ => None,
    }
}

/// Whether the evaluation that gives `v` found an error.
fn fails(v: &DeclVal) -> bool {
    matches!(
        v,
        DeclVal::Constant(Err(Stop::Failed))
            | DeclVal::Subtype(Err(Stop::Failed))
            | DeclVal::Object(Err(Stop::Failed))
            | DeclVal::Unit(Err(Stop::Failed))
    )
}

/// Whether `v` has no value because its evaluation led back to its arena.
fn on_cycle(v: &DeclVal) -> bool {
    matches!(
        v,
        DeclVal::Deferred(Why::Parts)
            | DeclVal::Constant(Err(Stop::NotStatic(Why::Parts)))
            | DeclVal::Subtype(Err(Stop::NotStatic(Why::Parts)))
            | DeclVal::Object(Err(Stop::NotStatic(Why::Parts)))
    )
}

/// Whether the instances of a library package evaluate a declaration that has
/// the value `v` in the package: any other keeps that value.
pub(super) fn of_instance(v: &DeclVal) -> bool {
    needs_instance(v) || fails(v) || on_cycle(v)
}

/// Whether evaluation left the value `v` out.
fn unknown(v: &DeclVal) -> bool {
    matches!(
        v,
        DeclVal::Deferred(_)
            | DeclVal::Constant(Err(Stop::NotStatic(_)))
            | DeclVal::Subtype(Err(Stop::NotStatic(_)))
            | DeclVal::Object(Err(Stop::NotStatic(_)))
    )
}

/// Whether the value `v` of a declaration is missing, other than that of a
/// deferred constant, which its full declaration gives (LRM 4.8).
pub(super) fn lacking(v: &DeclVal) -> bool {
    unknown(v) && !matches!(v, DeclVal::Deferred(Why::DeferredConstant))
}

/// The evaluated declarations of `arena`, an arena of the uninstantiated
/// package or subprogram of the instance `site`, in that instance.
pub(crate) fn instance_values(
    db: &dyn Db,
    project: Project,
    site: Container,
    arena: Arena,
) -> Arc<ArenaValues> {
    order::before(db, project, || Step::Values(site.clone(), arena));
    instance_values_query(db, project, site, arena)
}

#[salsa::tracked(returns(clone), cycle_result = values_cycle)]
pub(crate) fn instance_values_query(
    db: &dyn Db,
    project: Project,
    site: Container,
    arena: Arena,
) -> Arc<ArenaValues> {
    db.note_execution("instance_values");
    let step = Step::Values(site.clone(), arena);
    let _active = order::Active::enter(step.clone());
    let info = instance_info(db, project, site.clone());
    let out = Arc::new(values_with(db, project, site, arena, info, false).0);
    order::evaluated(db, step);
    out
}

/// The evaluated declarations of `arena` in the instance `site` whose
/// formals have the values `info` gives them.
fn values_with(
    db: &dyn Db,
    project: Project,
    site: Container,
    arena: Arena,
    info: Arc<InstanceInfo>,
    elaborated: bool,
) -> (ArenaValues, Nested) {
    let Some(shape) = &info.shape else {
        return Default::default();
    };
    if arena != shape.spec && Some(arena) != shape.body {
        return Default::default();
    }
    // A library package and its body are arenas of their own, evaluated
    // apart from any instance: a declaration whose value there does not
    // wait for a generic keeps it, unless it fails, which is an error of
    // the instance (LRM 14.4.2.9). The uninstantiated unit of an instance declared in a
    // declarative part shares its arena with the code that may use the
    // instance, whose evaluation must not wait on this one: there every
    // declaration of the unit is evaluated here, and the others of the
    // arena when the unit reads them.
    let base = shape
        .prefix
        .is_empty()
        .then(|| arena_values(db, project, arena));
    let cx = Rc::new(Cx::new(db, project, arena));
    let n = cx.tree().decls.len();
    let mut slots = Vec::with_capacity(n);
    let mut todo = Vec::new();
    let mut outside = vec![false; n];
    let nested = InNested::new(db, project, arena, shape);
    for (i, outside) in outside.iter_mut().enumerate() {
        let d = DeclId(i as u32);
        let given = (arena == shape.spec)
            .then(|| info.values.iter().find(|(x, _)| *x == d))
            .flatten();
        if let Some((_, g)) = given {
            slots.push(Slot::Done(g.clone()));
            continue;
        }
        let inside = cx.table_key(d).is_some_and(|k| shape.inside(&k));
        match &base {
            Some(b) => {
                // None on a cycle of evaluations.
                let v = (b.decls.get(i).cloned()).unwrap_or(DeclVal::Deferred(Why::Parts));
                if inside && of_instance(&v) {
                    slots.push(Slot::Todo);
                    if !nested.has(i) {
                        todo.push(d);
                    }
                } else {
                    slots.push(Slot::Done(v));
                }
            }
            None => {
                slots.push(Slot::Todo);
                if inside && !nested.has(i) {
                    todo.push(d);
                }
                *outside = !inside;
            }
        }
    }
    let mut ev = Ev::with_cx(db, project, cx, Own::Lazy(slots));
    ev.global_subtypes = base
        .as_ref()
        .map(|b| b.global_subtypes.clone())
        .unwrap_or_default();
    ev.global_subtypes.resize(n, false);
    ev.apart = apart(&site);
    ev.inst.outside = outside;
    if ev.apart.is_some() {
        ev.elaborate_inside(shape);
    }
    let parent = ev.parent_scope(&info);
    ev.inst.elaborated = elaborated;
    let root = ev.inst.register(site, info.clone(), parent, None);
    ev.inst.root = root;
    ev.inst.cur = root;
    ev.give_enclosing();
    for &d in &todo {
        let _ = ev.own_decl(d);
    }
    // The package instances declared in an instance elaborated with the
    // values of its actuals are elaborated with it (LRM 14.4.2.9).
    if elaborated && arena == shape.spec {
        for i in 0..n {
            let d = DeclId(i as u32);
            if nested.has(i)
                || ev.root_cx.tree().decl(d).kind != crate::hir::DeclKind::PackageInstance
            {
                continue;
            }
            if let Some(k) = ev.root_cx.table_key(d)
                // Its own instance is declared in the arena too, and is not in it.
                && shape.inside(&k)
            {
                let site = ev.map_container(&Container::Decl(k.clone()));
                let _ = ev.nested_values(&site);
            }
        }
    }
    // Declarations outside the unit, evaluated because it read them, are
    // reported where they are, by the evaluation of their arena, as
    // `outside` has it; so are those of an instance of a subprogram, whose
    // generics its instantiation reports and whose parameters have no value
    // here.
    let issues = if base.is_some() || shape.subprogram.is_none() {
        std::mem::take(&mut ev.issues)
    } else {
        Vec::new()
    };
    let decls = (0..n)
        .map(|i| {
            let d = DeclId(i as u32);
            match &ev.own {
                Own::Lazy(slots) => match slots.get(i) {
                    // The evaluator of an instance shares no value.
                    Some(Slot::Done(v)) => v.clone(),
                    _ if todo.contains(&d) => DeclVal::Deferred(Why::Cycle),
                    _ => DeclVal::None,
                },
                Own::Done(v) => v.decls.get(i).cloned().unwrap_or_default(),
            }
        })
        .collect();
    let nested = std::mem::take(&mut ev.inst.nested)
        .into_iter()
        .filter_map(|(c, v)| v.map(|(a, v)| (c, a, v)))
        .collect();
    let values = ArenaValues {
        decls,
        global_subtypes: std::mem::take(&mut ev.global_subtypes),
        issues,
        shapes: Vec::new(),
        effects: std::mem::take(&mut ev.effects),
    };
    (values, nested)
}

/// The package instances declared in an instance elaborated with the
/// values of its actuals, each as that instance sees it, with the values
/// of its specification, elaborated with those of the instance.
pub(crate) type Nested = Vec<(Container, Arena, Arc<ArenaValues>)>;

fn values_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _site: Container,
    _arena: Arena,
) -> Arc<ArenaValues> {
    // No declaration at all: each is left to elaboration.
    Arc::default()
}

/// An instance an evaluator has met.
pub(crate) struct Scope {
    pub site: Container,
    pub info: Arc<InstanceInfo>,
    /// The instance whose declarations the code of this instance sees around
    /// its own, or 0.
    pub parent: u32,
    /// The instance as elaboration gives it, where that is more than static
    /// evaluation does.
    pub(super) elab: Option<Arc<super::packages::ElabPackage>>,
}

impl Scope {
    pub(super) fn shape(&self) -> Option<&Shape> {
        self.info.shape.as_ref()
    }

    /// Whether `k`, seen through no instance, is a declaration of the
    /// uninstantiated unit or of its body, or a generic its subprogram
    /// body declares again.
    fn inside(&self, k: &DeclKey) -> bool {
        self.shape().is_some_and(|s| s.inside(k)) || self.info.renamed.iter().any(|(b, _)| b == k)
    }

    /// Whether every generic is a constant whose actual waits for a generic
    /// of the uninstantiated package that declares the instance, so that the
    /// declarations of the library package it is an instance of have the
    /// values they have there: those that read a generic wait for it.
    fn waits(&self) -> bool {
        let generic =
            |v: &DeclVal| matches!(v, DeclVal::Constant(Err(Stop::NotStatic(Why::Generic))));
        self.shape()
            .is_some_and(|s| s.prefix.is_empty() && s.subprogram.is_none())
            && self.info.packages.is_empty()
            && self.info.subprograms.is_empty()
            && !self.info.values.is_empty()
            && self.info.values.iter().all(|(_, v)| generic(v))
    }

    /// The declaration `k` stands for: the generic of the uninstantiated
    /// subprogram for one its body declares again (LRM 4.10), else `k`.
    pub(crate) fn canonical(&self, k: &DeclKey) -> DeclKey {
        self.info
            .renamed
            .iter()
            .find(|(b, _)| b == k)
            .map_or_else(|| k.clone(), |(_, s)| s.clone())
    }
}

/// The instances an evaluator has met, by id: 0 is no instance.
#[derive(Default)]
pub(crate) struct Scopes {
    list: Vec<Rc<Scope>>,
    ids: FastMap<Container, u32>,
    /// The instance the code being evaluated belongs to.
    pub cur: u32,
    /// The instance whose declarations the evaluator's own arena holds.
    pub root: u32,
    /// What is known of types under each instance.
    pub(super) types: FastMap<(u32, Ty), R<Arc<super::direct::TypeInfo>>>,
    /// Whether the root instance is elaborated with the values of its
    /// actuals where it is declared (LRM 14.4.2.9), and the values of
    /// the package instances declared in it, elaborated with its own.
    pub(super) elaborated: bool,
    pub(super) nested: FastMap<Container, Option<(Arena, Arc<ArenaValues>)>>,
    /// Per declaration of the evaluator's own arena, whether it lies outside
    /// the instance being elaborated: its failures are reported where it is
    /// elaborated.
    pub(super) outside: Vec<bool>,
    /// The package instances of the subprograms called, by the arena of the
    /// subprogram, as the environment has them.
    pub(super) called: FastMap<Arena, Vec<(Container, Arc<super::packages::ElabPackage>)>>,
    /// The home each call under an instance runs in, if it needs one, with
    /// what it calls there.
    pub(super) homed: FastMap<(u32, DeclKey), Option<super::home::HomeCall>>,
}

impl Scopes {
    pub(crate) fn register(
        &mut self,
        site: Container,
        info: Arc<InstanceInfo>,
        parent: u32,
        elab: Option<Arc<super::packages::ElabPackage>>,
    ) -> u32 {
        self.list.push(Rc::new(Scope {
            site: site.clone(),
            info,
            parent,
            elab,
        }));
        let id = self.list.len() as u32;
        self.ids.insert(site, id);
        id
    }

    /// Forget which instance each name denotes, but the one being
    /// evaluated, as the environment binds others. Their ids are not used
    /// again. Whether any was known.
    pub(super) fn rebind(&mut self) -> bool {
        self.called.clear();
        self.homed.clear();
        if self.ids.is_empty() {
            return false;
        }
        let root = self.root;
        self.ids.retain(|_, id| *id == root);
        self.types.clear();
        true
    }

    pub(crate) fn get(&self, id: u32) -> Option<Rc<Scope>> {
        id.checked_sub(1)
            .and_then(|i| self.list.get(i as usize))
            .cloned()
    }

    /// Whether the root instance is declared in the instance `id`, or its
    /// uninstantiated package is, directly or through others.
    fn around_root(&self, id: u32) -> bool {
        let mut at = self.root;
        while let Some(s) = self.get(at)
            && s.parent < at
        {
            if s.parent == id {
                return id != 0;
            }
            at = s.parent;
        }
        false
    }

    /// Whether what `k` denotes depends on the current instance: it is a
    /// declaration of its uninstantiated unit, or one seen through an
    /// interface package or package instance declared there.
    pub(crate) fn depends_cur(&self, k: &DeclKey) -> bool {
        if self.cur == 0 {
            return false;
        }
        match &k.instance {
            None => self.inside_cur(k),
            Some(j) => matches!(&j.container, Container::Decl(c) if self.inside_cur(c)),
        }
    }

    /// Whether `k` is a declaration of the uninstantiated unit of the
    /// current instance or of an instance it is declared in, seen through
    /// no instance.
    pub(crate) fn inside_cur(&self, k: &DeclKey) -> bool {
        self.owner(k) != 0
    }

    /// The innermost of the current instance and the instances it is
    /// declared in whose uninstantiated unit declares `k`, or 0.
    pub(crate) fn owner(&self, k: &DeclKey) -> u32 {
        let mut id = self.cur;
        // Each parent was registered before its child.
        while let Some(s) = self.get(id) {
            if s.inside(k) {
                return id;
            }
            if s.parent >= id {
                break;
            }
            id = s.parent;
        }
        0
    }
}

/// What a call of a subprogram runs under instances: the subprogram whose
/// body runs and the instance it belongs to, and the declaration whose
/// parameter defaults apply, with its instance (LRM 6.5.6.2).
#[derive(Debug, Clone)]
pub(super) struct Target {
    pub body: DeclKey,
    pub bscope: u32,
    pub formal: DeclKey,
    pub fscope: u32,
}

impl Ev<'_> {
    /// The id of the instance `site`, registered on first use; None when
    /// evaluation does not follow its instantiation.
    pub(crate) fn scope_id(&mut self, site: &Container) -> Option<u32> {
        if let Some(&id) = self.inst.ids.get(site) {
            return Some(id);
        }
        let site = &self.denoted(site);
        if let Some(&id) = self.inst.ids.get(site) {
            return Some(id);
        }
        let elab = match self.elaborated_package(site) {
            None => self.elaborated_in_subprogram(site),
            found => found,
        };
        if elab.is_none()
            && let Some(actual) = self.formal_package(site)
        {
            let id = self.scope_id(&actual)?;
            self.inst.ids.insert(site.clone(), id);
            return Some(id);
        }
        let info = match &elab {
            Some(p) => p.info.clone(),
            None => instance_info(self.db, self.project, site.clone()),
        };
        info.shape.as_ref()?;
        let parent = self.parent_scope(&info);
        Some(self.inst.register(site.clone(), info, parent, elab))
    }

    /// The instance that `site`, a generic package of another instance seen
    /// through that one, denotes there: its actual (LRM 6.5.5, 8.3).
    fn formal_package(&mut self, site: &Container) -> Option<Container> {
        let Container::Decl(k) = site else {
            return None;
        };
        let j = k.instance.as_ref()?;
        let formal = k.uninstantiated();
        if !matches!(
            decl_kind(self.db, &formal),
            Some(DeclKind::InterfacePackage { .. })
        ) {
            return None;
        }
        let outer = self.scope_id(&j.container)?;
        let sc = self.inst.get(outer)?;
        sc.info
            .packages
            .iter()
            .find(|(f, _)| *f == formal)
            .map(|(_, c)| c.clone())
    }

    /// The id of the instance whose declarations the code of an instance
    /// sees around its own, registered first; 0 for none, as for an instance
    /// of a library package, whose code sees no declaration of the package
    /// the instance is declared in.
    pub(crate) fn parent_scope(&mut self, info: &InstanceInfo) -> u32 {
        let library = info
            .shape
            .as_ref()
            .is_some_and(|s| s.prefix.is_empty() && s.subprogram.is_none());
        match &info.within {
            // The instantiation names it as it does the instance it is in.
            Some(o) if common(self.db, o, info.outer.as_ref()).is_some() => {
                self.scope_id(o).unwrap_or(0)
            }
            Some(o) => {
                // What the body of a subprogram declares is named as in the
                // uninstantiated package, so it is seen from the instance that
                // has the instantiation (LRM 4.9).
                let outer = self.outer_scope(info).unwrap_or(0);
                let saved = std::mem::replace(&mut self.inst.cur, outer);
                let o = self.map_container(o);
                self.inst.cur = saved;
                self.scope_id(&o).unwrap_or(0)
            }
            None if library => 0,
            None => self.outer_scope(info).unwrap_or(0),
        }
    }

    /// The id of the instance that has the instantiation of `info`, 0 where
    /// none has it; None when evaluation does not follow that instance.
    pub(super) fn outer_scope(&mut self, info: &InstanceInfo) -> Option<u32> {
        if let Some(o) = &info.outer {
            return self.scope_id(o);
        }
        // An instance in the body of a subprogram is named as in the
        // uninstantiated package, also where the subprogram is of an instance
        // (LRM 4.9).
        let Some(Container::Decl(k)) = info.shape.as_ref().map(|s| &s.inst.container) else {
            return Some(0);
        };
        let Some(c) = (self.env.as_ref()).and_then(|e| e.holder(k.arena)).cloned() else {
            return Some(0);
        };
        match self.is_within_itself(info, &c) {
            true => Some(0),
            false => self.scope_id(&c),
        }
    }

    /// Whether the instance `holder`, or one around it, is another one of the
    /// package of `info`, an instance in its body. A name in the generic map
    /// is then one of either instance (LRM 4.9), so evaluation does not follow
    /// the one around.
    fn is_within_itself(&self, info: &InstanceInfo, holder: &Container) -> bool {
        let package = |c: &Container| package_of(self.db, self.project, c);
        let Some(own) = info.shape.as_ref().and_then(|s| package(&s.inst.container)) else {
            return false;
        };
        let mut around = std::iter::successors(Some(holder), |c| match c {
            Container::Decl(DeclKey {
                instance: Some(i), ..
            }) => Some(&i.container),
            Container::Decl(k) => self.env.as_ref()?.holder(k.arena),
            Container::Unit(_) => None,
        });
        around.any(|c| package(c).as_ref() == Some(&own))
    }

    /// `c` as the current instance sees it: an interface package of the
    /// instance denotes its actual (LRM 6.5.5), and a package instance
    /// declared in the uninstantiated package is seen through the
    /// instance.
    pub(super) fn map_container(&self, c: &Container) -> Container {
        let Container::Decl(ck) = c else {
            return c.clone();
        };
        // An instance declared in another instance: the latter as the
        // current instance sees it.
        if ck.instance.is_some() {
            let within: Vec<&DeclKey> = super::packages::around(ck).collect();
            self.db.note_steps("instances around", within.len());
            let mut outer: Option<Container> = None;
            for k in within.into_iter().rev() {
                outer = match (&k.instance, outer) {
                    (Some(j), Some(outer)) => (outer != j.container).then(|| {
                        Container::Decl(DeclKey {
                            instance: Some(Arc::new(Instance::new(outer, j.depth))),
                            ..k.clone()
                        })
                    }),
                    (Some(_), None) => None,
                    (None, _) => Some(self.map_container(&Container::Decl(k.clone()))),
                };
            }
            return outer.unwrap_or_else(|| c.clone());
        }
        let Some(sc) = self.inst.get(self.inst.owner(ck)) else {
            return c.clone();
        };
        if let Some((_, a)) = sc.info.packages.iter().find(|(k, _)| k == ck) {
            return a.clone();
        }
        let Some(shape) = sc.shape() else {
            return c.clone();
        };
        Container::Decl(DeclKey {
            instance: Some(shape.inst.clone()),
            ..ck.clone()
        })
    }

    /// Why the instance `key` is declared in, as the code being evaluated
    /// names it, is one of instances without end, if it is.
    #[cold]
    pub(super) fn endless(&self, key: &DeclKey) -> Option<Arc<str>> {
        let site = self.denoted(&self.map_container(&key.instance.as_ref()?.container));
        instance_info(self.db, self.project, site).endless.clone()
    }

    /// Why the instance `key` is declared in is not followed.
    #[cold]
    pub(super) fn unfollowed(&mut self, key: &DeclKey) -> Why {
        let Some(i) = &key.instance else {
            return Why::Instance;
        };
        let site = self.denoted(&self.map_container(&i.container));
        let info = instance_info(self.db, self.project, site.clone());
        if info.endless.is_some() {
            Why::Endless
        } else if info.recursive {
            // An actual of the instance being elaborated leads back to it.
            if let Some(table) = self.env.as_ref().and_then(|e| e.instances())
                && table.elaborates(&site)
            {
                self.early = Some(key.clone());
                return Why::Order;
            }
            Why::Parts
        } else {
            Why::Instance
        }
    }

    /// The instance a declaration belongs to as the code being evaluated
    /// names it, with the declaration in the uninstantiated unit; None for
    /// a declaration of no instance.
    pub(super) fn scoped(&mut self, key: &DeclKey) -> Option<(u32, DeclKey)> {
        if let Some(j) = &key.instance {
            let c = self.map_container(&j.container);
            let s = self.scope_id(&c)?;
            return Some((s, key.uninstantiated()));
        }
        let s = self.inst.owner(key);
        if s != 0 {
            let k = self.inst.get(s)?.canonical(key);
            return Some((s, k));
        }
        None
    }

    /// The declaration `k` of the uninstantiated unit of instance `s`, as
    /// that instance has it.
    pub(super) fn instance_decl(&mut self, s: u32, k: &DeclKey) -> DeclVal {
        let Some(sc) = self.inst.get(s) else {
            return DeclVal::Deferred(Why::Instance);
        };
        let (file, ast, key) = crate::infer::split(k.arena);
        let table = table_query(self.db, file, ast, key);
        let Some(d) = table.find(k) else {
            return DeclVal::Deferred(Why::Typing);
        };
        let mut v = self.instance_part_decl(s, &sc, k.arena, d);
        // During elaboration a deferred constant of the instance has the
        // value of its full declaration in the body of the instance, which
        // is elaborated with it (LRM 4.8, 4.9, 14.4.2.9).
        if matches!(v, DeclVal::Deferred(Why::DeferredConstant)) {
            if self.env.is_none() {
                return v;
            }
            if let Some((body, full)) = super::deferred_full_query(self.db, self.project, k.clone())
            {
                v = self.instance_part_decl(s, &sc, body, full);
                // Reported as a deferred constant without a value.
                if self.early.take().is_some() {
                    v = DeclVal::Deferred(Why::Parts);
                }
            }
        }
        if subprogram_site(&sc.site)
            && unknown(&v)
            && !matches!(
                v,
                DeclVal::Deferred(Why::Endless)
                    | DeclVal::Constant(Err(Stop::NotStatic(Why::Endless)))
                    | DeclVal::Subtype(Err(Stop::NotStatic(Why::Endless)))
                    | DeclVal::Object(Err(Stop::NotStatic(Why::Endless)))
            )
        {
            return DeclVal::Deferred(Why::Local);
        }
        v
    }

    /// The declaration `d` of `arena`, the arena of the declaration or the
    /// body of the instance `sc` with id `s`.
    fn instance_part_decl(&mut self, s: u32, sc: &Scope, arena: Arena, d: DeclId) -> DeclVal {
        if s == self.inst.root && arena == self.root_arena() {
            return self.own_decl(d);
        }
        let values = match sc.elab.as_ref().and_then(|p| p.values(arena)) {
            Some(values) => {
                // One of the instances that wait for each other, or the one
                // being elaborated, read by an actual of its own. What its
                // own declarations read of it lacks a value for a reason
                // reported where that is lost.
                if (self.inst.root != s || self.inst.cur != s)
                    && values.decls.get(d.0 as usize).is_some_and(lacking)
                    && let Some(table) = self.env.as_ref().and_then(|e| e.instances())
                    && (table.waits_with(&sc.site) || table.elaborates(&sc.site))
                {
                    return self.early_part(sc, arena, d);
                }
                values.clone()
            }
            None => {
                if let Some(v) = self.nested_decl(sc, arena, d) {
                    return v;
                }
                // The values of an instance around the root one may read the
                // root one in turn: what the root reads of it is evaluated
                // here, as what lies outside an uninstantiated package is.
                if arena == self.root_arena() && self.inst.around_root(s) {
                    return self.own_decl(d);
                }
                if self.env.is_none() && sc.waits() {
                    return arena_values(self.db, self.project, arena)
                        .decls
                        .get(d.0 as usize)
                        .cloned()
                        .unwrap_or(DeclVal::Deferred(Why::Generic));
                }
                let values = instance_values(self.db, self.project, sc.site.clone(), arena);
                // The body of the instance being elaborated comes after its
                // declaration (LRM 14.4.2.9).
                if s == self.inst.root
                    && sc.shape().is_none_or(|x| x.spec != arena)
                    && self.env.is_some()
                    && values.decls.get(d.0 as usize).is_none_or(lacking)
                {
                    return self.early_part(sc, arena, d);
                }
                if values.decls.get(d.0 as usize).is_some_and(lacking)
                    && let Some(site) = self.passed_as(&sc.site)
                {
                    instance_values(self.db, self.project, site, arena)
                } else {
                    values
                }
            }
        };
        if values.global_subtypes.get(d.0 as usize) == Some(&true) {
            self.global = true;
        }
        values
            .decls
            .get(d.0 as usize)
            .cloned()
            .unwrap_or(DeclVal::Deferred(Why::Parts))
    }

    /// The declaration `d` of `arena` in the instance `sc`, read before it is
    /// elaborated in every order of the instances and their bodies (LRM 14.2,
    /// 14.4.1): the name that reads it is reported.
    #[cold]
    fn early_part(&mut self, sc: &Scope, arena: Arena, d: DeclId) -> DeclVal {
        if let Some(shape) = sc.shape()
            && let Some(k) = self.cx_of(arena).table_key(d)
        {
            self.early = Some(DeclKey {
                instance: Some(shape.inst.clone()),
                ..k
            });
        }
        DeclVal::Deferred(Why::Order)
    }

    /// The declaration `d` of the specification of the instance of scope
    /// `sc`, a package instance declared in the specification of the root
    /// instance, when
    /// the root is elaborated with the values of its actuals: the nested
    /// instance is elaborated with them too (LRM 14.4.2.9), once.
    fn nested_decl(&mut self, sc: &Scope, arena: Arena, d: DeclId) -> Option<DeclVal> {
        if !self.inst.elaborated
            || self
                .inst
                .get(self.inst.root)
                .is_none_or(|r| sc.info.outer.as_ref() != Some(&r.site))
            || sc.shape().is_none_or(|x| x.spec != arena)
        {
            return None;
        }
        let (_, values) = self.nested_values(&sc.site)?;
        values.decls.get(d.0 as usize).cloned()
    }

    /// The values of the specification of the package instance `site`,
    /// declared in the specification of the root instance as the root
    /// sees it, elaborated with the values the root has, once; None when
    /// no actual of it was left to elaboration.
    fn nested_values(&mut self, site: &Container) -> Option<(Arena, Arc<ArenaValues>)> {
        if let Some(v) = self.inst.nested.get(site) {
            return v.clone();
        }
        let Container::Decl(nk) = site else {
            return None;
        };
        if nk.arena != self.root_arena() {
            return None;
        }
        let raw = Container::Decl(nk.uninstantiated());
        // The actuals are read in the root instance.
        let cur = std::mem::replace(&mut self.inst.cur, self.inst.root);
        self.inst.nested.insert(site.clone(), None);
        let found = elaborated_instance(self, &raw);
        self.inst.cur = cur;
        let (values, nested) = match found {
            Some((a, v, n)) => (Some((a, Arc::new(v))), n),
            None => (None, Vec::new()),
        };
        // Those declared in it in turn, as the root sees them.
        self.inst
            .nested
            .extend(nested.into_iter().map(|(c, a, v)| (c, Some((a, v)))));
        self.inst.nested.insert(site.clone(), values.clone());
        values
    }

    /// Give the generics of the instances around the root one that are
    /// declared in the evaluator's own arena their values.
    pub(super) fn give_enclosing(&mut self) {
        let mut at = self.inst.root;
        while let Some(s) = self.inst.get(at)
            && s.parent < at
        {
            at = s.parent;
            let Some(s) = self.inst.get(at) else { break };
            if s.shape().is_some_and(|x| x.spec == self.root_arena()) {
                for (d, v) in &s.info.values {
                    self.set_own(*d, v.clone());
                }
            }
        }
    }

    /// Give the declaration `d` of the evaluator's own arena its value.
    pub(super) fn set_own(&mut self, d: DeclId, v: DeclVal) {
        if let Own::Lazy(slots) = &mut self.own
            && let Some(s) = slots.get_mut(d.0 as usize)
        {
            *s = Slot::Done(v);
        }
    }

    /// What a type of the current instance's uninstantiated unit is in
    /// that instance: a generic type is the subtype of its actual (LRM
    /// 6.5.3), named where the instantiation is; another type is the
    /// type of the same declaration in the instance (LRM 4.9).
    pub(super) fn scoped_info(&mut self, ty: &Ty) -> R<Arc<super::direct::TypeInfo>> {
        // The instance whose unit declares the type, of those the code
        // being evaluated is in.
        let s = match ty {
            Ty::Decl(k) if k.instance.is_none() => match self.inst.owner(k) {
                0 => self.inst.cur,
                s => s,
            },
            _ => self.inst.cur,
        };
        if let Some(i) = self.inst.types.get(&(s, ty.clone())) {
            return i.clone();
        }
        let Ty::Decl(k) = ty else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let Some(sc) = self.inst.get(s) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let k = &sc.canonical(k);
        let r = if let Some(j) = &k.instance {
            // A type seen through an interface package or a package
            // instance declared in the unit.
            let c = self.map_container(&j.container);
            let lifted = Ty::Decl(DeclKey {
                instance: Some(Arc::new(Instance::new(c, j.depth))),
                ..k.clone()
            });
            let saved = std::mem::replace(&mut self.inst.cur, 0);
            let r = self.info(&lifted);
            self.inst.cur = saved;
            r
        } else if matches!(decl_kind(self.db, k), Some(DeclKind::InterfaceType)) {
            match ty::instance_types(self.db, self.project, sc.site.clone()).actual(k) {
                Some(ty::Actual::Type(a)) => {
                    let base = a.base.clone();
                    let outer = self.outer_scope(&sc.info).unwrap_or(0);
                    let saved = std::mem::replace(&mut self.inst.cur, outer);
                    let r = self.info(&base);
                    self.inst.cur = saved;
                    r
                }
                // The generic type of a generic package, whose actual
                // elaboration knows (LRM 6.5.5, 14.3.3.3).
                _ => match self.formal_type(&sc, k) {
                    Some(base) => {
                        let saved = std::mem::replace(&mut self.inst.cur, 0);
                        let r = self.info(&base);
                        self.inst.cur = saved;
                        r
                    }
                    None => Err(Stop::NotStatic(Why::Generic)),
                },
            }
        } else {
            match sc.shape() {
                Some(shape) => {
                    let lifted = Ty::Decl(DeclKey {
                        instance: Some(shape.inst.clone()),
                        ..k.clone()
                    });
                    self.info(&lifted)
                }
                None => Err(Stop::NotStatic(Why::Generic)),
            }
        };
        self.inst.types.insert((s, ty.clone()), r.clone());
        r
    }

    /// The type of the subtype the generic type `k` of instance `sc`
    /// denotes, as its values give it.
    fn formal_type(&self, sc: &Scope, k: &DeclKey) -> Option<Ty> {
        let (file, ast, key) = crate::infer::split(k.arena);
        let d = table_query(self.db, file, ast, key).find(k)?;
        match sc.info.values.iter().find(|(x, _)| *x == d)? {
            (_, DeclVal::Subtype(Ok(s))) => Some(s.ty().clone()),
            _ => None,
        }
    }

    /// A generic type seen through an instance: the subtype of its actual.
    pub(super) fn instance_type_info(
        &mut self,
        k: &DeclKey,
    ) -> Option<R<Arc<super::direct::TypeInfo>>> {
        if !matches!(decl_kind(self.db, k), Some(DeclKind::InterfaceType)) {
            return None;
        }
        let (s, base) = self.scoped(k)?;
        let saved = std::mem::replace(&mut self.inst.cur, s);
        let r = self.scoped_info(&Ty::Decl(base));
        self.inst.cur = saved;
        Some(r)
    }

    /// What a call of `key` runs, where the code being evaluated names it.
    pub(super) fn target(&mut self, key: &DeclKey) -> R<Target> {
        let plain = |k: &DeclKey, s: u32| Target {
            body: k.clone(),
            bscope: s,
            formal: k.clone(),
            fscope: s,
        };
        let Some((s, k)) = self.scoped(key) else {
            if key.instance.is_some()
                && let why @ (Why::Endless | Why::Parts | Why::Order) = self.unfollowed(key)
            {
                return Err(Stop::NotStatic(why));
            }
            match decl_kind(self.db, key) {
                // An instance of a subprogram runs the body of its
                // uninstantiated subprogram, with the parameters and
                // defaults of that subprogram (LRM 4.4).
                Some(DeclKind::Subprogram {
                    form: SubprogramForm::Instance,
                    ..
                }) => {
                    let s = self
                        .scope_id(&Container::Decl(key.clone()))
                        .ok_or(Stop::NotStatic(Why::Instance))?;
                    let u = self
                        .inst
                        .get(s)
                        .and_then(|sc| sc.shape().and_then(|x| x.subprogram.clone()))
                        .ok_or(Stop::NotStatic(Why::Instance))?;
                    return Ok(plain(&u, s));
                }
                // A generic subprogram or an uninstantiated subprogram
                // outside an instance denotes no subprogram yet.
                Some(DeclKind::InterfaceSubprogram { .. })
                | Some(DeclKind::Subprogram { generic: true, .. }) => {
                    return Err(Stop::NotStatic(Why::Generic));
                }
                _ => {}
            }
            // A subprogram declared in a body belongs to the instance of
            // the body that declares it.
            let s = if matches!(key.arena, Arena::Body(_)) {
                self.inst.cur
            } else {
                0
            };
            return Ok(plain(key, s));
        };
        let sc = self.inst.get(s).ok_or(Stop::NotStatic(Why::Instance))?;
        if sc.elab.as_ref().is_some_and(|p| p.opaque) {
            return Err(Stop::NotStatic(Why::Instance));
        }
        // A generic subprogram denotes the subprogram associated with it,
        // named where the instantiation is; the defaults of its parameters
        // are those of the generic (LRM 6.5.6.2).
        if matches!(
            decl_kind(self.db, &k),
            Some(DeclKind::InterfaceSubprogram { .. })
        ) {
            let Some((_, ov)) = sc.info.subprograms.iter().find(|(f, _)| *f == k) else {
                return Err(Stop::NotStatic(Why::Generic));
            };
            let Overload::Decl(a) = ov.clone() else {
                return Err(Stop::NotStatic(Why::Generic));
            };
            // One of the block that declares the instance, which is not the
            // one that calls it.
            if sc.elab.as_ref().is_some_and(|p| !p.runs(self.db, &a)) {
                return Err(Stop::NotStatic(Why::Instance));
            }
            let outer = self.outer_scope(&sc.info).unwrap_or(0);
            let saved = std::mem::replace(&mut self.inst.cur, outer);
            let t = self.target(&a);
            self.inst.cur = saved;
            let mut t = t?;
            t.formal = k;
            t.fscope = s;
            return Ok(t);
        }
        match decl_kind(self.db, &k) {
            // An instance of a subprogram declared in the package.
            Some(DeclKind::Subprogram {
                form: SubprogramForm::Instance,
                ..
            }) => {
                let lifted = DeclKey {
                    instance: sc.shape().map(|x| x.inst.clone()),
                    ..k.clone()
                };
                let s2 = self
                    .scope_id(&Container::Decl(lifted))
                    .ok_or(Stop::NotStatic(Why::Instance))?;
                let u = self
                    .inst
                    .get(s2)
                    .and_then(|x| x.shape().and_then(|y| y.subprogram.clone()))
                    .ok_or(Stop::NotStatic(Why::Instance))?;
                Ok(plain(&u, s2))
            }
            _ => Ok(plain(&k, s)),
        }
    }

    /// The predefined operation a generic subprogram denotes, when the
    /// actual associated with it is one (LRM 6.5.6.2, 6.5.7.2).
    pub(super) fn implicit_actual(&mut self, key: &DeclKey) -> Option<(Ty, u32)> {
        if self.inst.cur == 0 && key.instance.is_none() {
            return None;
        }
        let (s, k) = self.scoped(key)?;
        let sc = self.inst.get(s)?;
        match sc.info.subprograms.iter().find(|(f, _)| *f == k) {
            Some((_, Overload::Implicit(t, i))) => Some((t.clone(), *i)),
            _ => None,
        }
    }
}

impl Ev<'_> {
    /// A call of a generic subprogram whose actual is a predefined
    /// operation: the operation applied to the values of the actuals (LRM
    /// 6.5.6.2). None for any other call.
    pub(super) fn implicit_generic(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        actuals: &[crate::ir::Actual],
    ) -> R<Option<super::Value>> {
        let Some(operation) = self.implicit_actual(key) else {
            return Ok(None);
        };
        let mut args = Vec::with_capacity(actuals.len());
        for a in actuals {
            match a {
                crate::ir::Actual::Value(x) => args.push(self.expr_in(*x, None)?),
                _ => return Err(Stop::NotStatic(Why::Generic)),
            }
        }
        self.implicit_values(e, key, operation, args).map(Some)
    }

    /// The predefined operation `i` of the type `ty`, the actual of the
    /// generic subprogram `key`, applied to `args`.
    pub(super) fn implicit_values(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        (ty, i): (Ty, u32),
        args: Vec<super::Value>,
    ) -> R<super::Value> {
        // The operation is that of the type named where the instantiation
        // is.
        let outer = match self.scoped(key).and_then(|(s, _)| self.inst.get(s)) {
            Some(sc) => self.outer_scope(&sc.info).unwrap_or(0),
            None => 0,
        };
        let saved = std::mem::replace(&mut self.inst.cur, outer);
        let r = self.apply_implicit(e, &ty, i, args);
        self.inst.cur = saved;
        r
    }
}

/// The subprogram body of `t.body`: that of an uninstantiated subprogram
/// too, which [`crate::ir::callee`] leaves alone outside an instance.
pub(super) fn body_of(
    db: &dyn Db,
    project: Project,
    t: &Target,
) -> Result<hir::BodyId, crate::ir::Gap> {
    if matches!(
        decl_kind(db, &t.body),
        Some(DeclKind::Subprogram { generic: true, .. })
    ) {
        return crate::ir::subprogram_body_query(db, project, t.body.clone())
            .ok_or(crate::ir::Gap::Call);
    }
    crate::ir::callee(db, project, &t.body)
}

/// Whether the unit of `u` is a package instance.
#[cfg(test)]
pub(crate) fn is_package_instance(db: &dyn Db, u: crate::index::UnitSource) -> bool {
    crate::resolve::unit_id(db, u)
        .is_some_and(|i| i.kind == crate::index::UnitKind::PackageInstance)
}

/// Whether `sub` is fully constrained (LRM 5.1).
pub(super) fn closed(sub: &super::subtype::Sub) -> bool {
    use super::subtype::Sub;
    !sub.any(|s| matches!(s, Sub::Array(a) if a.bounds.is_none()))
}

/// Whether two types are the same declaration, seen through the same
/// instance or not. The values of the declarations of an instance carry
/// the types of the uninstantiated unit, and the code of the
/// uninstantiated unit names them so, while code outside it names them
/// through the instance (LRM 4.9); typing has matched the two already.
pub(crate) fn same_ty(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Decl(x), Ty::Decl(y)) => {
            x.name == y.name
                && x.arena == y.arena
                && x.which == y.which
                && x.region == y.region
                && (x.instance.is_none() || y.instance.is_none() || x.instance == y.instance)
        }
        _ => a == b,
    }
}

impl Ev<'_> {
    /// `'INSTANCE_NAME` or `'PATH_NAME` of `prefix` when it names a library
    /// package or package instance: the package based path of LRM 16.2.5,
    /// `:library:package:`, which holds no local item name for a package.
    /// Within an instance of a library package the name of the
    /// uninstantiated package denotes the instance (LRM 4.9), so the path
    /// is the instance's, found through the instances enclosing the code
    /// being evaluated; outside any instance of it the path depends on the
    /// instance (`generic`). None when the path is known only after
    /// elaboration.
    pub(super) fn package_path(&mut self, prefix: ExprId) -> R<Option<String>> {
        let Some(Res::Def(Def::Unit(u))) = self.cx.res_of(prefix) else {
            return Ok(None);
        };
        let unit = *u;
        if !crate::resolve::uninstantiated_unit(self.db, unit) {
            return self.site_path(&Container::Unit(unit));
        }
        // Outside the package and its body, the name denotes the
        // uninstantiated package itself.
        let here = self.cx.arena.unit();
        let own = here == unit
            || crate::resolve::unit_id(self.db, here)
                .zip(crate::resolve::unit_id(self.db, unit))
                .is_some_and(|(h, p)| {
                    h.kind == crate::index::UnitKind::PackageBody
                        && h.library == p.library
                        && h.primary == p.primary
                });
        if !own {
            return Ok(crate::resolve::unit_id(self.db, unit)
                .map(|id| format!(":{}:{}:", id.library, id.primary)));
        }
        let mut id = self.inst.cur;
        while let Some(sc) = self.inst.get(id) {
            if let Some(shape) = sc.shape()
                && shape.spec == Arena::Unit(unit)
                && shape.prefix.is_empty()
            {
                return self.site_path(&sc.site);
            }
            // The instance this one is declared in, if it is seen through
            // one.
            let Container::Decl(k) = &sc.site else { break };
            let Some(j) = &k.instance else { break };
            let Some(outer) = self.scope_id(&j.container) else {
                break;
            };
            id = outer;
        }
        Err(Stop::NotStatic(Why::Generic))
    }

    /// The package-based path of the package or package instance `c`
    /// (LRM 16.2.5): `:library:package:`, followed by the simple name of
    /// each package instance declared immediately in a package. None for
    /// a package with an instance-based path, known after elaboration; the
    /// path depends on the instance (`generic`) for a package instance
    /// declared in an uninstantiated package seen through no instance.
    fn site_path(&mut self, c: &Container) -> R<Option<String>> {
        use crate::index::UnitKind;
        match c {
            Container::Unit(u) => {
                if crate::resolve::uninstantiated_unit(self.db, *u) {
                    return Err(Stop::NotStatic(Why::Generic));
                }
                let Some(id) = crate::resolve::unit_id(self.db, *u) else {
                    return Ok(None);
                };
                Ok(matches!(
                    id.kind,
                    UnitKind::Package | UnitKind::PackageInstance | UnitKind::PackageBody
                )
                .then(|| format!(":{}:{}:", id.library, id.primary)))
            }
            Container::Decl(k) => {
                // Declared immediately in the package, or in the
                // uninstantiated package that the instance it is seen
                // through declares.
                let parent = match (&k.instance, k.arena) {
                    (Some(j), _) if k.region.len() == j.depth as usize => j.container.clone(),
                    (None, Arena::Unit(u)) if k.region.is_empty() => Container::Unit(u),
                    _ => return Ok(None),
                };
                Ok(self.site_path(&parent)?.map(|p| format!("{p}{}:", k.name)))
            }
        }
    }
}

/// The failures of the instantiations written in `arena`, reported there:
/// those of an actual at the actual, and those of a default or of a
/// declaration of the instance at the name of the uninstantiated unit, with
/// a note where evaluation stopped. The elaboration of a package instance
/// elaborates the instances its package declares too (LRM 14.4.2.9), so
/// their failures are among those of the declaration. An instance declared in
/// a generic package is not elaborated until that package is instantiated: its
/// failures are warnings where it is written.
pub(crate) fn instance_issues(db: &dyn Db, project: Project, arena: Arena) -> Vec<Issue> {
    let mut sites = Vec::new();
    if let Arena::Unit(u) = arena
        && crate::resolve::unit_id(db, u)
            .is_some_and(|i| i.kind == crate::index::UnitKind::PackageInstance)
    {
        sites.push((Container::Unit(u), false));
    }
    let declared = instance_declarations(db, arena);
    if !declared.is_empty() {
        let generic =
            matches!(arena, Arena::Unit(u) if super::packages::generic_unit(db, project, u));
        let nested = InNested::of(db, project, arena);
        sites.extend(declared.into_iter().map(|(i, k)| {
            let waits = generic || nested.has(i);
            (Container::Decl(k), waits)
        }));
    }
    let mut out = Vec::new();
    for (site, waits) in sites {
        let info = instance_info(db, project, site.clone());
        let mut found = info.issues.clone();
        if let (Some(shape), Some((_, name))) = (&info.shape, info.site) {
            let mut once = FastSet::default();
            let mut add = |a: Arena, issue: &Issue| {
                let issue = Issue {
                    expr: name,
                    related: issue.related.or(Some((a, Loc::Expr(issue.expr)))),
                    ..issue.clone()
                };
                if once.insert(issue.clone()) {
                    found.push(issue);
                }
            };
            for a in std::iter::once(shape.spec).chain(shape.body) {
                for issue in &instance_values(db, project, site.clone(), a).issues {
                    add(a, issue);
                }
            }
            if !waits && shape.subprogram.is_none() {
                let held = super::held::held(db, project, site.clone());
                for (a, issue) in &held.issues {
                    add(*a, issue);
                }
                found.extend(held.over_limit(name));
            }
        }
        if waits {
            found = found.into_iter().map(super::unless_instantiated).collect();
        }
        out.extend(found);
    }
    out
}

/// The package and subprogram instances declared in the package of the
/// instance `shape` and in its body, seen through that instance, with the
/// arena each is written in. Those of a generic package declared there belong
/// to its instances.
pub(super) fn instances_in(
    db: &dyn Db,
    project: Project,
    shape: &Shape,
) -> Vec<(Arena, Container)> {
    let mut out = Vec::new();
    for arena in std::iter::once(shape.spec).chain(shape.body) {
        let declared = instance_declarations(db, arena);
        if declared.is_empty() {
            continue;
        }
        let nested = InNested::new(db, project, arena, shape);
        out.extend(
            declared
                .into_iter()
                .filter(|(i, k)| !nested.has(*i) && shape.inside(k))
                .map(|(_, k)| {
                    let instance = Some(shape.inst.clone());
                    (arena, Container::Decl(DeclKey { instance, ..k }))
                }),
        );
    }
    out
}

/// The package and subprogram instances declared in `arena`.
fn instance_declarations(db: &dyn Db, arena: Arena) -> Vec<(usize, DeclKey)> {
    let (unit_tree, body);
    let tree: &hir::ItemTree = match arena {
        Arena::Unit(u) => {
            unit_tree = hir::item_tree(db, u);
            &unit_tree
        }
        Arena::Body(b) => {
            body = hir::body(db, b);
            &body.locals
        }
    };
    let mut table = None;
    let mut out = Vec::new();
    for (i, d) in tree.decls.iter().enumerate() {
        if !matches!(
            d.kind,
            DeclKind::PackageInstance
                | DeclKind::Subprogram {
                    form: SubprogramForm::Instance,
                    ..
                }
        ) {
            continue;
        }
        let table = table.get_or_insert_with(|| {
            let (file, ast, key) = crate::infer::split(arena);
            table_query(db, file, ast, key)
        });
        if let Some(k) = table.key(DeclId(i as u32)) {
            out.push((i, k.clone()));
        }
    }
    out
}

/// The declarations of the package instance `site`, declared in the arena
/// `at` evaluates, elaborated with the actuals `at` gives its formals in
/// the environment of the block being elaborated (LRM 14.4.2.9): static
/// evaluation left an actual that reads an external name, or an alias of
/// one, to elaboration (LRM 8.7). Each formal whose static value does not
/// wait for such an object keeps it. None when no formal waits.
pub(crate) fn elaborated_instance(
    at: &mut Ev<'_>,
    site: &Container,
) -> Option<(Arena, ArenaValues, Nested)> {
    let (db, project) = (at.db(), at.project);
    let info = instance_info(db, project, site.clone());
    let shape = info.shape.clone()?;
    if !info.values.iter().any(|(_, v)| left_to_elaboration(v)) {
        return None;
    }
    let (arena, _, map) = generic_map(db, site)?;
    if arena != at.arena() {
        return None;
    }
    let types = ty::instance_types(db, project, site.clone());
    // The evaluator of the formals' subtypes, under the instance as the
    // static evaluation of its actuals left it.
    let cx = Rc::new(Cx::new(db, project, shape.spec));
    let n = cx.tree().decls.len();
    let mut ev = Ev::with_cx(db, project, cx, Own::Lazy(vec![Slot::Todo; n]));
    ev.global_subtypes = vec![false; n];
    let parent = ev.parent_scope(&info);
    let root = ev.inst.register(site.clone(), info.clone(), parent, None);
    ev.inst.root = root;
    ev.inst.cur = root;
    ev.give_enclosing();
    for (d, v) in &info.values {
        if !left_to_elaboration(v) {
            ev.set_own(*d, v.clone());
        }
    }
    let at_cx = at.cx.clone();
    let mut values = info.values.clone();
    for (i, f) in types.formals.iter().enumerate() {
        let Some(d) = ev.root_cx.table_find(&f.key) else {
            continue;
        };
        let Some(slot) = values.iter_mut().find(|(x, _)| *x == d) else {
            continue;
        };
        if !left_to_elaboration(&slot.1) {
            continue;
        }
        let Some(DeclData::Object { subtype, .. }) = ev.decl_data(d) else {
            continue;
        };
        let Associated::Whole(HirActual::Expr(x)) =
            association(|f| at_cx.formal_of(f), &map, i, &f.key)
        else {
            continue;
        };
        let x = *x;
        let Ok(sub) = ev.indication(subtype) else {
            continue;
        };
        at.global = false;
        let value = at
            .expr_in(x, Some(&sub))
            .and_then(|v| at.convert_to(x, v, &sub))
            .map(|(value, sub)| Const {
                value,
                sub,
                global: true,
            });
        let v = super::direct::kept(DeclVal::Constant(value));
        ev.set_own(d, v.clone());
        slot.1 = v;
    }
    let info = Arc::new(InstanceInfo {
        values,
        ..(*info).clone()
    });
    let (mut out, nested) = values_with(db, project, site.clone(), shape.spec, info.clone(), true);
    // A declaration of the instance that fails is reported at the
    // instantiation, with a note where it is.
    if let Some((_, name)) = info.site {
        for i in &mut out.issues {
            i.related = i.related.or(Some((shape.spec, Loc::Expr(i.expr))));
            i.expr = name;
        }
    }
    Some((shape.spec, out, nested))
}

/// Whether static evaluation left the value of a formal to elaboration: it
/// reads an object, such as an external name (LRM 8.7), a generic of the
/// enclosing block or a generate parameter.
fn left_to_elaboration(v: &DeclVal) -> bool {
    super::waits_for_object(v) || needs_instance(v)
}
