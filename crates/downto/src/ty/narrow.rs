//! Name resolution narrowed by profile: the candidate set of every name use
//! after hiding (LRM 2008 12.3, 12.4).
//!
//! Name resolution collects overloadable declarations without comparing
//! profiles, and keeps the predefined operations of every type whose class
//! may declare the designator as a superset that never hides. Here each
//! candidate set of a name use is passed through [`hide_by_profile`] with
//! the visibility resolution reports for it ([`candidates_at`]):
//!
//! - a candidate hidden by a homograph is dropped, so `overloaded(n)`
//!   counts the visible candidates and a set of one becomes that
//!   declaration;
//! - the predefined operations of a type that declares no operation of the
//!   designator are dropped;
//! - a predefined operation hides a non-overloadable declaration of an
//!   enclosing region, and one declared around the place hides a
//!   non-overloadable declaration a use clause makes potentially visible
//!   (LRM 12.3, 12.4 a), as explicit declarations already do in name
//!   resolution.
//!
//! The signature of a subprogram instantiation has the generic types of the
//! uninstantiated subprograms that its name denotes (LRM 12.3 r). Where some
//! of these are hidden, their generic types are not visible there, and a mark
//! denotes what it does without them.
//!
//! A set that would keep no candidate stays as name resolution gave it.
//! Uses of one candidate, diagnostics and the other facts of resolution are
//! unchanged. Two imported declarations of which one is predefined and the
//! other is not overloadable both stay candidates.
use super::hiding::{Overloads, hide_by_profile};
use super::model::*;
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{self, BodyId, BodyKey, Expr};
use crate::index::{FileAstId, UnitSource};
use crate::resolve::{
    self, Arena, BindReport, DeclKey, Def, Res, Resolved, Site, UnitReport, candidates_at,
    decl_depth, resolve_name_query,
};
use std::sync::Arc;

/// The resolution of every unit of the host's files, and with `bundled`
/// of the bundled units, narrowed by profile.
pub fn bind_report(db: &dyn Db, project: Project, bundled: bool) -> BindReport {
    resolve::report_with(db, project, bundled, &|u| unit_bind_report(db, project, u))
}

/// The resolution of one design unit and its bodies, narrowed by profile.
pub fn unit_bind_report(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<UnitReport> {
    unit_bind_report_query(db, project, unit.file, unit.ast)
}

/// [`unit_bind_report`], kept so that analysing again without an edit only
/// collects the reports of the units.
#[salsa::tracked(returns(clone))]
pub fn unit_bind_report_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<UnitReport> {
    db.note_execution("unit bind report");
    let unit = UnitSource { file, ast };
    Arc::new(resolve::unit_report_with(db, project, unit, &|a| {
        narrowed(db, project, a)
    }))
}

/// The resolution of one arena narrowed by profile.
pub fn narrowed(db: &dyn Db, project: Project, arena: Arena) -> Arc<Resolved> {
    let (file, ast, key) = super::arena::split(arena);
    narrowed_query(db, project, file, ast, key)
}

#[salsa::tracked(returns(clone))]
pub fn narrowed_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<Resolved> {
    db.note_execution("narrowed");
    let unit = UnitSource {
        file,
        ast: unit_ast,
    };
    let arena = match key {
        None => Arena::Unit(unit),
        Some(BodyKey::Concurrent) => Arena::Body(BodyId::Concurrent(unit)),
        Some(BodyKey::Process(a)) => Arena::Body(BodyId::Process(unit, a)),
        Some(BodyKey::Subprogram(a)) => Arena::Body(BodyId::Subprogram(unit, a)),
    };
    let raw = resolve::resolved(db, project, arena);
    if !raw.uses.iter().any(|u| matches!(u.res, Res::Overloaded(_))) {
        return raw;
    }
    let selected = |e: crate::hir::ExprId| {
        let expr = match arena {
            Arena::Unit(u) => hir::decl_exprs(db, u).exprs.get(e.0 as usize).cloned(),
            Arena::Body(b) => hir::body(db, b).exprs.get(e.0 as usize).cloned(),
        };
        matches!(expr, Some(Expr::Selected { .. }))
    };
    let mut out = (*raw).clone();
    // One overload set looked up at many places of one region is narrowed
    // once. What narrowing gives depends on the candidates, the region of
    // the place, the use clauses of that region before it and what type
    // aliases declare of the name before it: the enclosing regions are the
    // same for every place of the region.
    type Place = Option<(resolve::ScopeId, u32, Vec<(Def, u32)>)>;
    type Sets = Vec<(Arc<[Def]>, Option<Res>)>;
    let mut memo: FastMap<(Place, Name), Sets> = FastMap::default();
    for u in &mut out.uses {
        let Res::Overloaded(defs) = &u.res else {
            continue;
        };
        let is_selected = match &u.site {
            Site::Expr(a, e) if *a == arena => selected(*e),
            _ => true,
        };
        let at = match (is_selected, u.at) {
            (false, Some(at)) => Some(at),
            _ => None,
        };
        let place = at.map(|f| {
            let aliased = if resolve::alias_before(db, f.scope, f.pos) {
                let v = resolve_name_query(db, project, f.scope, f.pos, u.name.clone());
                v.aliased.clone()
            } else {
                Vec::new()
            };
            let imports = resolve::imports_before(db, f.scope, f.pos);
            (f.scope, imports, aliased)
        });
        let sets = memo.entry((place, u.name.clone())).or_default();
        let known = sets
            .iter()
            .find(|(seen, _)| Arc::ptr_eq(seen, defs) || seen[..] == defs[..]);
        let res = match known {
            Some((_, res)) => res.clone(),
            None => {
                db.note_execution("narrow set");
                let res = candidates(db, project, &u.name, at, defs)
                    .and_then(|c| narrow(db, project, &u.name, defs, &c));
                sets.push((defs.clone(), res.clone()));
                res
            }
        };
        if let Some(res) = res {
            u.res = res;
        }
    }
    instance_signatures(db, project, arena, &raw, &mut out);
    Arc::new(out)
}

/// Resolve the type marks of the signatures in the subprogram instantiations
/// of `arena` again whose name denotes fewer subprograms in `out` than in
/// `raw`.
fn instance_signatures(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    raw: &Resolved,
    out: &mut Resolved,
) {
    let (exprs, body);
    let (decls, exprs) = match arena {
        Arena::Unit(u) => {
            exprs = hir::decl_exprs(db, u);
            (&exprs.decls[..], &exprs.exprs[..])
        }
        Arena::Body(b) => {
            body = hir::body(db, b);
            (&body.decl_data[..], &body.exprs[..])
        }
    };
    let mut places: FastMap<hir::ExprId, usize> = FastMap::default();
    for data in decls {
        let hir::DeclData::Subprogram {
            uninstantiated: Some(name),
            signature: Some(sig),
            ..
        } = data
        else {
            continue;
        };
        if !matches!(exprs[name.0 as usize], Expr::Name(_)) {
            continue;
        }
        if places.is_empty() {
            for (i, u) in raw.uses.iter().enumerate() {
                if let Site::Expr(a, e) = &u.site
                    && *a == arena
                {
                    places.entry(*e).or_insert(i);
                }
            }
        }
        let Some(&i) = places.get(name) else { continue };
        let (Some(at), true) = (raw.uses[i].at, raw.uses[i].res != out.uses[i].res) else {
            continue;
        };
        let named = match &out.uses[i].res {
            Res::Def(d) => vec![d.clone()],
            Res::Overloaded(ds) => ds.to_vec(),
            _ => continue,
        };
        let types = super::generic::generic_types(db, project, &named);
        for e in sig.params.iter().chain(&sig.result) {
            let (Expr::Name(n), Some(&i)) = (&exprs[e.0 as usize], places.get(e)) else {
                continue;
            };
            let mut found: Vec<Def> = (types.iter())
                .filter(|k| k.name == *n)
                .map(|k| Def::Decl(k.clone()))
                .collect();
            if found.is_empty() {
                let v = resolve_name_query(db, project, at.scope, at.pos, n.clone());
                found = v.candidates();
            }
            out.uses[i].res = match found.as_slice() {
                [] => Res::Unresolved,
                [one] => Res::Def(one.clone()),
                _ => Res::Overloaded(found.into()),
            };
        }
    }
}

/// The candidates `defs` of an overloaded use of `name` with their
/// visibility at `at`, the place of a simple name, or None when none of
/// them can hide another: explicit declarations all made visible by use
/// clauses (LRM 12.4 c), or all selected from one construct.
fn candidates(
    db: &dyn Db,
    project: Project,
    name: &Name,
    at: Option<resolve::Frame>,
    defs: &[Def],
) -> Option<Vec<Candidate>> {
    let own = |d: &Def| Candidate {
        def: d.clone(),
        visibility: match d {
            Def::Decl(k) | Def::Implicit(k) => Visibility::Direct(decl_depth(db, k)),
            _ => Visibility::Direct(0),
        },
    };
    match at {
        Some(at) => {
            let v = resolve_name_query(db, project, at.scope, at.pos, name.clone());
            let one_region = |defs: &[Def]| {
                match defs.first() {
                Some(Def::Decl(first)) => defs.iter().all(|d| {
                    matches!(d, Def::Decl(k) if k.arena == first.arena && k.region == first.region)
                }),
                _ => false,
            }
            };
            if v.implicit_from.is_empty()
                && (v.direct.is_empty() || v.via_use.is_empty() && one_region(&v.direct))
            {
                return None;
            }
            // A directly visible declaration that a use clause names too is
            // no homograph of itself and stays directly visible (LRM 12.3):
            // the direct candidates come first and replace the imported ones.
            let seen: FastMap<Def, Visibility> = candidates_at(db, project, at.scope, at.pos, name)
                .into_iter()
                .rev()
                .map(|c| (c.def, c.visibility))
                .collect();
            Some(
                defs.iter()
                    .map(|d| match seen.get(d) {
                        Some(&visibility) => Candidate {
                            def: d.clone(),
                            visibility,
                        },
                        None => own(d),
                    })
                    .collect(),
            )
        }
        None => {
            if !defs.iter().any(|d| matches!(d, Def::Implicit(_))) {
                return None;
            }
            Some(defs.iter().map(own).collect())
        }
    }
}

/// The resolution of a use whose candidates are `defs` after hiding, or
/// None when it keeps every candidate or would keep none.
fn narrow(
    db: &dyn Db,
    project: Project,
    name: &Name,
    defs: &[Def],
    candidates: &[Candidate],
) -> Option<Res> {
    let ov: Arc<Overloads> = hide_by_profile(db, project, name, candidates);
    let mut decls: FastSet<&DeclKey> = FastSet::default();
    let mut types: FastSet<&Ty> = FastSet::default();
    // The deepest region declaring a visible predefined operation, and
    // whether one is declared around the place at all.
    let mut implicit_depth: Option<u32> = None;
    for e in &ov.visible {
        match &e.overload {
            Overload::Decl(k) => {
                decls.insert(k);
            }
            Overload::Implicit(t, _) => {
                types.insert(t);
                if let Visibility::Direct(d) = e.visibility {
                    implicit_depth = implicit_depth.max(Some(d));
                }
            }
        }
    }
    let others: FastSet<&Def> = ov.other.iter().collect();
    let visibility: FastMap<&Def, Visibility> =
        candidates.iter().map(|c| (&c.def, c.visibility)).collect();
    // A non-overloadable declaration is a homograph of every predefined
    // operation of its designator (LRM 12.3): one of an enclosing region,
    // or one a use clause makes visible, is hidden by a predefined
    // operation declared around the place.
    let hidden_other = |d: &Def| match (implicit_depth, visibility.get(d)) {
        (Some(_), Some(Visibility::Imported)) => true,
        (Some(i), Some(Visibility::Direct(x))) => i > *x,
        _ => false,
    };
    let kept: Vec<Def> = defs
        .iter()
        .filter(|d| match d {
            // A generic type seen through an instance has the operations of
            // its actual (LRM 6.5.3).
            Def::Implicit(k) => types.contains(&super::implicit::implicit_type(db, project, k)),
            Def::Decl(k) if decls.contains(k) => true,
            _ => others.contains(d) && !hidden_other(d),
        })
        .cloned()
        .collect();
    match kept.as_slice() {
        [] => None,
        _ if kept.len() == defs.len() => None,
        [one] => Some(Res::Def(one.clone())),
        _ => Some(Res::Overloaded(kept.into())),
    }
}
