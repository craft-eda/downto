//! The header of an instance: its generics and ports (LRM 14.3).
//!
//! Each generic constant is elaborated in the order of the generic clause
//! (14.3.2, 14.3.3.1): its subtype indication, which may name the generics
//! before it, then its value, from the actual of the generic map, from the
//! host at the root, or from its default when it is unassociated or
//! associated with `open` (6.5.6.2). The value is converted to the subtype
//! of the formal and must belong to it (14.3.3.2). Then each port: its
//! subtype indication, with the index ranges of an unconstrained array port
//! taken from its actual (5.3.2.2 e 3); a signal actual must have a
//! matching element for each element of the formal, and the value of an
//! expression actual, or of the default of an unassociated port of mode in,
//! must belong to the formal's subtype (14.3.5).
//!
//! Not elaborated: the values of generic types, subprograms and packages,
//! individual associations of a formal by its parts (5.3.2.2 e 2), and
//! conversions in a formal part. Whatever depends on them is unknown and is
//! never diagnosed.
use super::block::{Generic, Header, mode_word};
use super::show::Show;
use super::{ElabIssue, code};
use crate::db::{Db, Project};
use crate::eval::{Const, Contexts, DeclVal, Env, Ev, Stop, Sub, Why};
use crate::hir::{
    self, Actual, Assoc, DeclData, DeclId, DeclKind, Expr, ExprId, ItemTree, ListKind, Mode,
    ObjectClass, Owner,
};
use crate::index::UnitSource;
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey, Def, Res, Table};
use std::rc::Rc;
use std::sync::Arc;

type R<T> = Result<T, Stop>;

/// Where the actuals of a header come from.
pub(super) enum Actuals<'x, 'a> {
    /// The generic and port maps of a direct instantiation, evaluated in
    /// the concurrent body of the instantiating architecture.
    Map {
        ev: &'x mut Ev<'a>,
        arena: Arena,
        body: &'x hir::Body,
        res: &'x FastMap<ExprId, Res>,
        generic_map: Option<&'x [Assoc]>,
        port_map: Option<&'x [Assoc]>,
    },
    /// The root: host values of generics by name.
    Host(&'x [(String, String)]),
}

/// How one formal is associated.
#[derive(Clone, Copy)]
enum Slot {
    /// Not associated, or associated with `open`.
    Open,
    /// As a whole, with this actual.
    Whole(ExprId),
    /// By its parts or through a conversion of its formal part.
    Parts,
}

/// The formals of `list` of an entity, in order.
pub(super) fn interface(tree: &ItemTree, table: &Table, list: ListKind) -> Vec<(DeclId, DeclKey)> {
    let mut out = Vec::new();
    for e in &tree.region(ItemTree::ROOT).entries {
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
fn whole_formal(body: &hir::Body, res: &FastMap<ExprId, Res>, f: ExprId) -> Option<DeclKey> {
    match body.exprs.get(f.0 as usize)? {
        Expr::Name(_) => match res.get(&f)? {
            Res::Formal(Some(Def::Decl(k))) => Some(k.uninstantiated()),
            _ => None,
        },
        _ => None,
    }
}

/// The formal at the root of a formal part that names a part of a formal
/// or converts it.
fn root_formal(body: &hir::Body, res: &FastMap<ExprId, Res>, f: ExprId) -> Option<DeclKey> {
    let mut e = f;
    for _ in 0..64 {
        match body.exprs.get(e.0 as usize)? {
            Expr::Name(_) => {
                return match res.get(&e)? {
                    Res::Formal(Some(Def::Decl(k))) => Some(k.uninstantiated()),
                    _ => None,
                };
            }
            Expr::Selected { prefix, .. } => e = *prefix,
            Expr::Apply { prefix, args } => {
                // `f(formal)`: a conversion of the formal.
                if let [a] = args.as_slice()
                    && a.formal.is_none()
                    && let Actual::Expr(x) = a.actual
                    && let Some(k) = whole_formal(body, res, x)
                {
                    return Some(k);
                }
                e = *prefix;
            }
            _ => return None,
        }
    }
    None
}

/// The association of each formal with the map, by position or by name
/// (LRM 6.5.7.1). A fault in the map was reported by typing; a formal it
/// touches is left unknown.
fn associate(
    body: &hir::Body,
    res: &FastMap<ExprId, Res>,
    formals: &[(DeclId, DeclKey)],
    map: Option<&[Assoc]>,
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
        let actual = match a.actual {
            Actual::Expr(x) | Actual::Inertial(x) => Some(x),
            _ => None,
        };
        let at = match a.formal {
            None => (i < formals.len()).then_some((i, true)),
            Some(f) => match whole_formal(body, res, f) {
                Some(k) => index.get(&k).map(|&j| (j, true)),
                None => root_formal(body, res, f)
                    .and_then(|k| index.get(&k).copied())
                    .map(|j| (j, false)),
            },
        };
        let Some((j, whole)) = at else {
            continue;
        };
        slots[j] = match (whole, actual, slots[j]) {
            (true, Some(x), Slot::Open) => Slot::Whole(x),
            (true, None, Slot::Open) => Slot::Open,
            _ => Slot::Parts,
        };
    }
    slots
}

/// The element-by-element match of a formal port and the signal actual
/// associated with it: the same number of index values in each dimension,
/// at every level of arrays and records. Some((text, short)) names the
/// first mismatch; `short` when the actual has fewer elements there.
fn mismatch(formal: &Sub, actual: &Sub) -> Option<(String, bool)> {
    match (formal, actual) {
        (Sub::Array(f), Sub::Array(a)) => {
            if let (Some(fb), Some(ab)) = (&f.bounds, &a.bounds) {
                for (d, (x, y)) in fb.iter().zip(ab).enumerate() {
                    if x.len() != y.len() {
                        let dim = if fb.len() > 1 {
                            format!(" in dimension {}", d + 1)
                        } else {
                            String::new()
                        };
                        return Some((
                            format!(
                                "{} elements in the port and {} in its actual{dim}",
                                x.len(),
                                y.len()
                            ),
                            y.len() < x.len(),
                        ));
                    }
                }
            }
            mismatch(&f.element, &a.element)
        }
        (Sub::Record(f), Sub::Record(a)) => {
            f.fields.iter().zip(&a.fields).find_map(|((n, x), (_, y))| {
                mismatch(x, y).map(|(m, short)| (format!("element {n}: {m}"), short))
            })
        }
        _ => None,
    }
}

/// Whether an array subtype leaves an index range open, at any level.
fn open(s: &Sub) -> bool {
    match s {
        Sub::Array(a) => a.bounds.is_none() || open(&a.element),
        Sub::Record(r) => r.fields.iter().any(|(_, f)| open(f)),
        _ => false,
    }
}

fn const_of(v: crate::eval::Value, sub: Sub, global: bool) -> Const {
    Const {
        value: v,
        sub,
        global,
    }
}

/// Elaborate the header of `entity`. Issues found while evaluating are
/// appended to `issues`: those of actuals in the instantiating body, and
/// those of defaults in the entity. An error is a host value that names no
/// generic or is no value of its subtype.
pub(super) fn elaborate(
    db: &dyn Db,
    project: Project,
    cxs: &mut Contexts,
    entity: UnitSource,
    arch: UnitSource,
    mut actuals: Actuals<'_, '_>,
    issues: &mut Vec<ElabIssue>,
) -> Result<Header, String> {
    let earena = Arena::Unit(entity);
    let tree = hir::item_tree(db, entity);
    let data = hir::decl_exprs(db, entity);
    let (file, ast, key) = crate::infer::split(earena);
    let table = crate::resolve::table_query(db, file, ast, key);
    let generics = interface(&tree, &table, ListKind::Generic);
    let ports = interface(&tree, &table, ListKind::Port);
    let (gslots, pslots) = match &actuals {
        Actuals::Map {
            body,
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
                associate(body, res, &generics, *generic_map),
                associate(body, res, &ports, *port_map),
            )
        }
        Actuals::Host(_) => (
            vec![Slot::Open; generics.len()],
            vec![Slot::Open; ports.len()],
        ),
    };
    if let Actuals::Host(values) = &actuals {
        for (name, _) in values.iter() {
            let n = crate::base::Name::new(name);
            if !generics.iter().any(|(_, k)| k.name == n) {
                return Err(format!("the root has no generic {name}"));
            }
        }
    }
    let show = Show::new(db, project);
    let mut ev = Ev::elaborating(db, project, earena, Rc::new(Env::default()), cxs);
    let mut out_generics = Vec::with_capacity(generics.len());
    for ((d, k), slot) in generics.iter().zip(&gslots) {
        let decl = tree.decl(*d);
        let DeclKind::InterfaceObject {
            class: ObjectClass::Constant,
            ..
        } = decl.kind
        else {
            out_generics.push((k.clone(), Generic::Other));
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
                    Actuals::Map { .. } => None,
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
                            Ok((v, s)) => Ok(const_of(v, s, false)),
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
                                Ok(const_of(v, s, pev.global))
                            })
                        }
                    }
                    (Slot::Parts, ..) => Err(Stop::NotStatic(Why::Unsupported)),
                    // Unassociated or open: the default (LRM 6.5.6.2,
                    // 14.3.3.1), checked like an actual (14.3.3.2).
                    _ => match init {
                        Some(e) => {
                            ev.global = false;
                            ev.expr_in(e, Some(&sub)).and_then(|v| {
                                let (v, s) = ev.convert_to(e, v, &sub)?;
                                Ok(const_of(v, s, ev.global))
                            })
                        }
                        None => {
                            if let Actuals::Host(_) = actuals {
                                let at = subtype;
                                issues.push(ElabIssue {
                                    arena: earena,
                                    expr: at,
                                    code: code::ROOT_GENERIC,
                                    severity: crate::eval::Severity::Error,
                                    message: format!(
                                        "generic {} of the root has no default and no value is given (LRM 6.5.6.2)",
                                        k.name
                                    ),
                                    related: None,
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
    // Ports, in the environment of every generic (LRM 14.3.4, 14.3.5).
    let mut out_ports = Vec::with_capacity(ports.len());
    for ((d, k), slot) in ports.iter().zip(&pslots) {
        let decl = tree.decl(*d);
        let mode = match decl.kind {
            DeclKind::InterfaceObject { mode, .. } => mode,
            _ => Mode::In,
        };
        let formal = match ev.decl(*d) {
            DeclVal::Object(s) => s,
            _ => Err(Stop::NotStatic(Why::Typing)),
        };
        let init = match data.decls.get(d.0 as usize) {
            Some(DeclData::Object { init, .. }) => *init,
            _ => None,
        };
        let sub = match (formal, slot, &mut actuals) {
            (Err(s), ..) => Err(s),
            (Ok(f), Slot::Whole(x), Actuals::Map { ev: pev, arena, .. }) => {
                port_actual(pev, &show, *arena, &f, mode, *x, &k.name, issues)
            }
            (Ok(f), Slot::Parts, _) => {
                if open(&f) {
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(f)
                }
            }
            (Ok(f), _, Actuals::Map { .. }) => {
                // An unassociated port of mode in takes its default (LRM
                // 6.5.6.3, 14.3.5), which must belong to its subtype.
                if mode == Mode::In
                    && let Some(e) = init
                    && !open(&f)
                {
                    ev.global = false;
                    let _ = ev
                        .expr_in(e, Some(&f))
                        .and_then(|v| ev.convert_to(e, v, &f));
                }
                if open(&f) {
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(f)
                }
            }
            // The ports of the root are associated by the host (LRM 14.2).
            (Ok(f), _, Actuals::Host(_)) => {
                if open(&f) {
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(f)
                }
            }
        };
        ev.bind_instance(k.clone(), DeclVal::Object(sub.clone()));
        out_ports.push((k.clone(), sub));
    }
    for i in ev.take_issues() {
        issues.push(ElabIssue::of(earena, i));
    }
    if let Actuals::Map { ev: pev, arena, .. } = &mut actuals {
        for i in pev.take_issues() {
            issues.push(ElabIssue::of(*arena, i));
        }
    }
    Ok(Header {
        entity,
        arch,
        generics: Arc::from(out_generics),
        ports: Arc::from(out_ports),
    })
}

/// Whether the scalar subtype `a` is compatible with `b`: its range is
/// null, or each of its bounds belongs to `b` (LRM 5.2.1).
fn compatible(a: &crate::eval::subtype::Scalar, b: &crate::eval::subtype::Scalar) -> bool {
    a.range.is_null()
        || (b.range.contains(&a.range.left.value()) && b.range.contains(&a.range.right.value()))
}

/// The subtype of a port associated in whole with the actual `x`, and the
/// checks of LRM 14.3.5 on the association.
#[allow(clippy::too_many_arguments)]
fn port_actual(
    pev: &mut Ev<'_>,
    show: &Show<'_>,
    arena: Arena,
    formal: &Sub,
    mode: Mode,
    x: ExprId,
    name: &crate::base::Name,
    issues: &mut Vec<ElabIssue>,
) -> R<Sub> {
    if !pev.is_typed(x) {
        return if open(formal) {
            Err(Stop::NotStatic(Why::Typing))
        } else {
            Ok(formal.clone())
        };
    }
    let mut error = |message: String, code: &'static str| {
        issues.push(ElabIssue {
            arena,
            expr: x,
            code,
            severity: crate::eval::Severity::Error,
            message,
            related: None,
        });
    };
    match pev.actual_sub(x) {
        // A signal or port, or an element or slice of one.
        Ok(Some(actual)) => {
            if open(formal) {
                // The index ranges of the object denoted by the actual
                // (LRM 5.3.2.2 e 3).
                return if open(&actual) {
                    Err(Stop::NotStatic(Why::Unsupported))
                } else {
                    Ok(actual)
                };
            }
            match mismatch(formal, &actual) {
                // LRM 14.3.5 requires a matching element of the actual
                // for each element of the formal.
                Some((m, true)) => error(
                    format!(
                        "the actual of port {name} has no matching element for each element of the port: {m} (LRM 14.3.5)"
                    ),
                    code::PORT_SHAPE,
                ),
                // An actual with more elements passes that check, but the
                // first update of the port, or of the actual from it, needs
                // matching elements both ways (LRM 14.7.3.4); a linkage
                // port has no value to update.
                Some((m, false)) if mode != Mode::Linkage => error(
                    format!(
                        "port {name} has no matching element for each element of its actual: {m}, so the first update of their values fails (LRM 14.7.3.4)"
                    ),
                    code::PORT_SHAPE,
                ),
                _ => {}
            }
            // A scalar signal actual: for a port that reads it, the
            // actual's subtype must be compatible with the port's; for a
            // port that drives it, the port's with the actual's.
            if let (Sub::Scalar(f), Sub::Scalar(a)) = (formal, &actual) {
                let reads = matches!(mode, Mode::In | Mode::Inout);
                let drives = matches!(mode, Mode::Out | Mode::Inout | Mode::Buffer);
                if reads && !compatible(a, f) {
                    error(
                        format!(
                            "the subtype {} of the actual is not compatible with the subtype {} of port {name} of mode {} (LRM 14.3.5, 5.2.1)",
                            show.sub(&actual),
                            show.sub(formal),
                            mode_word(mode)
                        ),
                        code::PORT_SUBTYPE,
                    );
                } else if drives && !compatible(f, a) {
                    error(
                        format!(
                            "the subtype {} of port {name} of mode {} is not compatible with the subtype {} of the actual (LRM 14.3.5, 5.2.1)",
                            show.sub(formal),
                            mode_word(mode),
                            show.sub(&actual)
                        ),
                        code::PORT_SUBTYPE,
                    );
                }
            }
            Ok(formal.clone())
        }
        // An expression: its value must belong to the formal's subtype,
        // and gives the index ranges of an unconstrained formal.
        Ok(None) => {
            pev.global = false;
            match pev
                .expr_in(x, Some(formal))
                .and_then(|v| pev.convert_to(x, v, formal))
            {
                Ok((_, s)) => Ok(s),
                Err(e) => {
                    if open(formal) {
                        Err(e)
                    } else {
                        Ok(formal.clone())
                    }
                }
            }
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
