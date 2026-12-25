//! Generic maps of package and subprogram headers whose actuals need a
//! generic of the same header before it has a value (LRM 6.5.7.2, 14.3.3).
//!
//! The generics of a package or subprogram are in scope in the generic map
//! of its own header (LRM 4.2.1, 4.7, 12.2), so an actual there can name
//! one of them. The associations are elaborated in the order of the generic
//! clause, whatever order the map gives them in, and each gives its generic
//! a value (LRM 14.3.3.1, 14.3.3.2). So an actual can read a generic declared before the
//! one it is associated with; one that reads the generic itself, or a later
//! one, reads an object without a value, which is an error (LRM 14.4.1).
//!
//! A generic type, subprogram or package denotes what its actual denotes
//! (LRM 6.5.5, 6.5.6.2). One associated with itself, directly or through
//! others of the header, denotes nothing, so its actual is not the type,
//! subprogram or instance that LRM 6.5.7.2 requires. The text does not say
//! whether an actual may name a later one that does denote something, so
//! that is accepted.
use super::data::Exprs;
use super::{Arena, Def, Issue, NameUse, Res, Site, code};
use crate::base::{FastMap, Name};
use crate::hir::{Actual, Assoc, BinaryOp, Choice, Constraint, DeclKind, Expr, ExprId};

/// The issues of the generic map `map` of a header with the
/// generics `generics`, in their order. `uses` are the name uses resolution
/// recorded for the map, and `kind` gives the kind of a declaration.
pub(super) fn header_map_issues(
    arena: Arena,
    exprs: &Exprs,
    generics: &[(Name, Def)],
    map: &[Assoc],
    uses: &[NameUse],
    kind: impl Fn(&Def) -> Option<DeclKind>,
) -> Vec<Issue> {
    let ordinal: FastMap<&Def, usize> = generics
        .iter()
        .enumerate()
        .map(|(i, (_, d))| (d, i))
        .collect();
    // The generics of the header that names of the map denote.
    let mut named: FastMap<ExprId, usize> = FastMap::default();
    for u in uses {
        if let (Site::Expr(a, e), Res::Def(d)) = (&u.site, &u.res)
            && *a == arena
            && let Some(&i) = ordinal.get(d)
        {
            named.insert(*e, i);
        }
    }
    if named.is_empty() {
        return Vec::new();
    }
    let constant =
        |i: usize| matches!(kind(&generics[i].1), Some(DeclKind::InterfaceObject { .. }));
    let mut out = Vec::new();
    let mut issue = |e: ExprId, other: usize, message: String| {
        out.push(Issue {
            code: code::GENERIC_BEFORE_VALUE,
            site: Site::Expr(arena, e),
            message,
            related: vec![(
                match &generics[other].1 {
                    Def::Decl(k) => Site::Decl(k.clone()),
                    _ => Site::Expr(arena, e),
                },
                "declared here".to_owned(),
            )],
        });
    };
    // For each generic that is no constant, the one of the header that its
    // actual names, with that name.
    let mut denotes: Vec<Option<(usize, ExprId)>> = vec![None; generics.len()];
    for (n, a) in map.iter().enumerate() {
        let (Actual::Expr(actual) | Actual::Inertial(actual)) = a.actual else {
            continue;
        };
        let (i, whole) = match a.formal {
            None => (n, true),
            Some(f) => {
                let (root, whole) = root_name(exprs, f);
                match generics.iter().position(|(g, _)| Some(g) == root) {
                    Some(i) => (i, whole),
                    None => continue,
                }
            }
        };
        if i >= generics.len() {
            continue;
        }
        let g = &generics[i].0;
        if !constant(i) {
            let mark = root_expr(exprs, actual);
            if let Some(&j) = named.get(&mark)
                && !constant(j)
            {
                denotes[i] = Some((j, mark));
            }
        }
        // The constants the elaboration of the association reads: in the
        // value of a constant, or in the constraint of a subtype.
        for e in reads(exprs, actual) {
            let Some(&j) = named.get(&e) else { continue };
            let other = &generics[j].0;
            if !constant(j) || j < i {
                continue;
            }
            if j > i {
                issue(
                    e,
                    j,
                    format!(
                        "generic {other} is read here for the association of {g}, which is \
                         elaborated before that of {other}, so it has no value yet (LRM \
                         14.3.3.1, 14.4.1)"
                    ),
                );
            } else if whole {
                // The text gives no order among the associations of the
                // subelements of one generic, so one that reads another
                // subelement is accepted.
                issue(
                    e,
                    j,
                    format!(
                        "generic {g} is associated with a value read from {g} itself, which \
                         has none yet (LRM 14.3.3.2, 14.4.1)"
                    ),
                );
            }
        }
    }
    // Each cycle once, at its first generic.
    for i in 0..generics.len() {
        let mut at = denotes[i];
        for _ in 0..generics.len() {
            match at {
                Some((j, _)) if j > i => at = denotes[j],
                _ => break,
            }
        }
        if let (Some((j, _)), Some((_, e))) = (at, denotes[i])
            && j == i
        {
            let g = &generics[i].0;
            issue(
                e,
                i,
                format!(
                    "generic {g} is associated with {g} itself{}, so it denotes nothing (LRM \
                     6.5.7.2)",
                    if denotes[i].is_some_and(|(j, _)| j == i) {
                        ""
                    } else {
                        ", through other generics of this map"
                    }
                ),
            );
        }
    }
    out
}

/// The generic a formal names, and whether it names all of it.
fn root_name(exprs: &Exprs, formal: ExprId) -> (Option<&Name>, bool) {
    let mut root = root_expr(exprs, formal);
    while let Expr::Selected { prefix, .. } = exprs.expr(root) {
        root = root_expr(exprs, *prefix);
    }
    let name = match exprs.expr(root) {
        Expr::Name(n) => Some(n),
        _ => None,
    };
    (name, root == formal)
}

/// The name before any parenthesised group: the mark of a subtype
/// indication, or the array of an indexed name or slice.
fn root_expr(exprs: &Exprs, mut e: ExprId) -> ExprId {
    loop {
        match exprs.expr(e) {
            Expr::Subtype(si) => e = si.mark,
            Expr::Apply { prefix, .. } => e = *prefix,
            _ => return e,
        }
    }
}

/// The names whose values the evaluation of `root` reads for certain, in
/// source order. The prefix of an attribute name is not read, nor is the
/// right operand of an operator that may not evaluate it (LRM 9.2.2). A
/// choice of an aggregate that is a simple name is left out, as it can name
/// an element of a record.
fn reads(exprs: &Exprs, root: ExprId) -> Vec<ExprId> {
    let mut out = Vec::new();
    let mut todo = vec![root];
    while let Some(e) = todo.pop() {
        match exprs.expr(e) {
            Expr::Name(_) => out.push(e),
            // An expanded name of the generic, or an element of its value.
            Expr::Selected { prefix, .. } => {
                out.push(e);
                todo.push(*prefix);
            }
            Expr::Attribute { .. } => {}
            Expr::Apply { prefix, args } => {
                todo.extend(args.iter().rev().filter_map(|a| match a.actual {
                    Actual::Expr(x) | Actual::Inertial(x) => Some(x),
                    _ => None,
                }));
                todo.push(*prefix);
            }
            Expr::Aggregate(list) => {
                for el in list.iter().rev() {
                    todo.push(el.value);
                    // An array aggregate evaluates its choices (LRM 9.3.3.3).
                    // A simple name, which a record aggregate can hold too
                    // (LRM 9.3.3.1), is left to typing, so it is no read.
                    todo.extend(el.choices.iter().flatten().rev().filter_map(|c| match c {
                        Choice::Expr(x) => Some(*x),
                        _ => None,
                    }));
                }
            }
            Expr::Binary {
                op: BinaryOp::And | BinaryOp::Or | BinaryOp::Nand | BinaryOp::Nor,
                lhs,
                ..
            } => todo.push(*lhs),
            Expr::Subtype(si) => {
                let mut cs: Vec<&Constraint> = si.constraint.iter().collect();
                while let Some(c) = cs.pop() {
                    match c {
                        Constraint::Range(r) => todo.push(*r),
                        Constraint::Array { index, element } => {
                            todo.extend(index.iter().flatten().copied());
                            cs.extend(element.as_deref());
                        }
                        Constraint::Record(list) => {
                            cs.extend(list.iter().filter_map(|(_, c)| c.as_ref()));
                        }
                    }
                }
            }
            x => crate::hir::expr_children(x, &mut todo),
        }
    }
    out
}
