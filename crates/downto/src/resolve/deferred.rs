//! Names of a deferred constant before its full declaration (LRM 4.8).
//!
//! Inside the package declaration that declares a deferred constant, and
//! inside the body of that package up to the end of the constant's full
//! declaration, a name of the constant may only appear in the default
//! expression of a local generic, a local port or a formal parameter.
//! Elsewhere there it is an error (DT0222). Two forms that the text
//! excludes but common practice accepts are deviations of the strict mode
//! table: such a name in the default of a formal generic (DT0915) and as
//! the prefix of an attribute name (DT0916).
//!
//! The check runs once per arena over the name uses resolution recorded,
//! and only does work for a name that denotes a deferred constant.
use super::data::{Exprs, Items, items};
use super::scope::{Frame, chain};
use super::table::{ItemDef, table};
use super::{Arena, Def, DeclKey, Issue, NameUse, Res, Site};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::hir::{
    Choice, Constraint, DeclData, DeclKind, EntryKind, Expr, ExprId, ListKind, Owner,
    Resolution,
};
use crate::index::UnitKind;

/// The default expression an expression lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Default {
    /// Of a local generic, a local port or a formal parameter: allowed.
    Allowed,
    /// Of a formal generic: the deviation DT0915.
    FormalGeneric,
}

/// The issues of the name uses `uses` of `arena` that denote a deferred
/// constant where LRM 4.8 does not allow it. `kind` gives the kind of the
/// declaration a definition denotes.
pub(super) fn deferred_issues(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    held: &Items,
    exprs: &Exprs,
    uses: &[NameUse],
    kind: impl Fn(&Def) -> Option<DeclKind>,
) -> Vec<Issue> {
    let t = table(db, arena);
    let tree = held.tree();
    let mut found: Vec<(&Site, Option<ExprId>, &DeclKey, Frame, &Name)> = Vec::new();
    for u in uses {
        let Res::Def(def @ Def::Decl(k)) = &u.res else {
            continue;
        };
        // An entity designator of an attribute specification names the
        // constant at the place of the specification (LRM 7.2).
        let (e, at) = match (&u.site, u.at) {
            (Site::Expr(a, e), Some(at)) if *a == arena => (Some(*e), at),
            (Site::Item(a, d, _), _)
                if *a == arena
                    && matches!(tree.decl(*d).kind, DeclKind::AttributeSpec { .. }) =>
            {
                match t.at.get(d.0 as usize) {
                    Some(&(r, p)) => (None, Frame::new(arena, r, p)),
                    None => continue,
                }
            }
            _ => continue,
        };
        if k.instance.is_none()
            && matches!(kind(def), Some(DeclKind::Constant { deferred: true }))
        {
            found.push((&u.site, e, k, at, &u.name));
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    // The defaults of interface objects, with what they allow, and the
    // prefixes of attribute names.
    let mut defaults: FastMap<ExprId, Default> = FastMap::default();
    for region in &tree.regions {
        let Owner::Interface(list) = region.owner else {
            continue;
        };
        let allowed = match region.parent.map(|p| &tree.region(p).owner) {
            Some(Owner::Decl(o)) => match tree.decl(*o).kind {
                DeclKind::Component => Default::Allowed,
                _ if list == ListKind::Parameter => Default::Allowed,
                _ => Default::FormalGeneric,
            },
            _ if list == ListKind::Parameter => Default::Allowed,
            _ => Default::FormalGeneric,
        };
        for e in &region.entries {
            if let EntryKind::Decl(d) = e.kind
                && matches!(tree.decl(d).kind, DeclKind::InterfaceObject { .. })
                && let DeclData::Object { init: Some(x), .. } = exprs.decl(d)
            {
                for y in descendants(exprs, *x) {
                    defaults.insert(y, allowed);
                }
            }
        }
    }
    let mut prefixes: FastSet<ExprId> = FastSet::default();
    for x in all_exprs(exprs) {
        if let Expr::Attribute { prefix, .. } = exprs.expr(x) {
            prefixes.insert(*prefix);
        }
    }
    let mut out = Vec::new();
    for (site, e, k, at, name) in found {
        let default = e.and_then(|e| defaults.get(&e).copied());
        if default == Some(Default::Allowed) || !restricted(db, project, k, at) {
            continue;
        }
        let (code, message) = if default == Some(Default::FormalGeneric) {
            (
                crate::base::strict::DEFERRED_GENERIC_DEFAULT,
                format!(
                    "deferred constant {name} is named in the default of a formal generic \
                     before its full declaration; LRM 4.8 admits there only the defaults of \
                     component generics and ports and of subprogram parameters"
                ),
            )
        } else if e.is_none() {
            (
                crate::base::strict::DEFERRED_ATTRIBUTE_PREFIX,
                format!(
                    "deferred constant {name} is named by an attribute specification before \
                     its full declaration, which LRM 4.8 does not admit"
                ),
            )
        } else if e.is_some_and(|e| prefixes.contains(&e)) {
            (
                crate::base::strict::DEFERRED_ATTRIBUTE_PREFIX,
                format!(
                    "deferred constant {name} is the prefix of an attribute name before its \
                     full declaration, which LRM 4.8 does not admit"
                ),
            )
        } else {
            (
                super::code::DEFERRED_EARLY,
                format!(
                    "deferred constant {name} is named before the end of its full \
                     declaration, other than in a default of a component generic or port or \
                     of a subprogram parameter (LRM 4.8)"
                ),
            )
        };
        out.push(Issue {
            code,
            site: site.clone(),
            message,
            related: vec![(Site::Decl(k.clone()), "deferred here".to_owned())],
        });
    }
    out
}

/// Whether a place lies in the package declaration that declares the
/// deferred constant `k`, or in the body of that package before the end of
/// the constant's full declaration. A place in a package body without a
/// full declaration of the constant is not: the missing completion is
/// reported already (DT0220), and its uses would repeat that.
fn restricted(db: &dyn Db, project: Project, k: &DeclKey, at: Frame) -> bool {
    let t = table(db, k.arena);
    let Some(d) = t.find(k) else { return false };
    let Some(&(holder, _)) = t.at.get(d.0 as usize) else {
        return false;
    };
    // Only a package declaration declares deferred constants (LRM 4.7,
    // 6.4.2.2); a constant without a value elsewhere is reported apart.
    let held = items(db, k.arena);
    let package = match held.tree().regions.get(holder.0 as usize).map(|r| &r.owner) {
        Some(Owner::Unit(UnitKind::Package)) => true,
        Some(Owner::Decl(x)) => matches!(held.tree().decl(*x).kind, DeclKind::Package { .. }),
        _ => false,
    };
    if !package {
        return false;
    }
    let mut in_body_without_full = false;
    for f in chain(db, project, at) {
        let ft = table(db, f.scope.arena);
        let region = ft
            .lookup
            .get(f.scope.region.0 as usize)
            .copied()
            .unwrap_or(f.scope.region);
        if f.scope.arena == k.arena && region == holder {
            return !in_body_without_full;
        }
        let fi = items(db, f.scope.arena);
        let tree = fi.tree();
        let body = match tree.regions.get(region.0 as usize).map(|r| &r.owner) {
            Some(Owner::Unit(UnitKind::PackageBody)) => true,
            Some(Owner::Decl(x)) => matches!(tree.decl(*x).kind, DeclKind::PackageBody),
            _ => false,
        };
        // The full declarations of the constant in this region: one that
        // ends before the place puts the place in the package body after
        // it.
        let mut full = ft
            .region(region)
            .names
            .get(&k.name)
            .into_iter()
            .flatten()
            .filter(|i| {
                matches!(i.def, ItemDef::Decl(x)
                    if matches!(tree.decl(x).kind, DeclKind::Constant { deferred: false }))
            })
            .peekable();
        if body && full.peek().is_none() {
            in_body_without_full = true;
        }
        if full.any(|i| i.pos < f.pos) {
            return false;
        }
    }
    false
}

/// Every expression of an arena.
fn all_exprs(exprs: &Exprs) -> impl Iterator<Item = ExprId> + '_ {
    let n = match exprs {
        Exprs::Unit(e) => e.exprs.len(),
        Exprs::Body(b) => b.exprs.len(),
    };
    (0..n as u32).map(ExprId)
}

/// An expression and every expression inside it, subtype indications
/// included.
fn descendants(exprs: &Exprs, root: ExprId) -> Vec<ExprId> {
    let mut out = Vec::new();
    let mut todo = vec![root];
    while let Some(x) = todo.pop() {
        out.push(x);
        match exprs.expr(x) {
            Expr::Subtype(si) => {
                todo.push(si.mark);
                let mut rs: Vec<&Resolution> = si.resolution.iter().collect();
                while let Some(r) = rs.pop() {
                    match r {
                        Resolution::Function(f) => todo.push(*f),
                        Resolution::Element(r) => rs.push(r),
                        Resolution::Record(list) => rs.extend(list.iter().map(|(_, r)| r)),
                        Resolution::Missing => {}
                    }
                }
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
            Expr::Qualified { mark, operand } => {
                todo.push(*mark);
                todo.push(*operand);
            }
            Expr::Aggregate(list) => {
                for el in list {
                    todo.push(el.value);
                    for c in el.choices.iter().flatten() {
                        if let Choice::Expr(c) = c {
                            todo.push(*c);
                        }
                    }
                }
            }
            e => crate::hir::expr_children(e, &mut todo),
        }
    }
    out
}
