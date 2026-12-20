//! Hiding by profile (LRM 2008 12.3, 12.4): which candidates of an
//! overload set name resolution collected stay visible once profiles are
//! known.
//!
//! Name resolution collects overloadable declarations as a candidate set
//! and treats predefined operations as a superset that never hides. With
//! types, two candidates with the same designator and the same parameter
//! and result type profile are homographs, and:
//!
//! - a declaration in an inner region hides a homograph of an outer one;
//! - in one region an explicit declaration hides the predefined operation
//!   it is a homograph of;
//! - a declaration directly visible at the place hides every homograph a
//!   use clause would make potentially visible (12.4 a);
//! - of two potentially visible homographs, an explicit declaration hides
//!   a predefined operation (12.4 b);
//! - two different potentially visible explicit homographs hide each
//!   other, so neither is visible: a real conflict, which is an error
//!   where overload resolution would need either (12.4).
//!
//! Candidates without a known profile are never hidden and hide nothing.
use super::arena::decl_type;
use super::implicit::implicit_ops;
use super::model::*;
use crate::base::Name;
use crate::db::{Db, Project};
use crate::resolve::{Def, Pos, ScopeId, resolve_name_query};
use std::sync::Arc;

/// One overloadable candidate after expanding predefined operations.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Entry {
    pub overload: Overload,
    pub signature: Option<Signature>,
    pub visibility: Visibility,
    /// An explicit declaration rather than a predefined operation.
    pub explicit: bool,
}

/// Why a candidate is not visible.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Hidden {
    /// By this homograph.
    By(Overload),
    /// By a potentially visible explicit homograph from another
    /// declaration: the two hide each other.
    Conflict(Overload),
}

/// The candidates of an overload set that stay visible, and those that do
/// not with the reason.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Overloads {
    pub visible: Vec<Entry>,
    pub hidden: Vec<(Entry, Hidden)>,
    /// Declarations that are not overloadable, kept as they came.
    pub other: Vec<Def>,
}

/// Apply hiding by profile to the candidates of `name`.
pub fn hide_by_profile(
    db: &dyn Db,
    project: Project,
    name: &Name,
    candidates: &[Candidate],
) -> Arc<Overloads> {
    hide_by_profile_query(db, project, name.clone(), candidates.into())
}

#[salsa::tracked(returns(clone))]
pub fn hide_by_profile_query(
    db: &dyn Db,
    project: Project,
    name: Name,
    candidates: Arc<[Candidate]>,
) -> Arc<Overloads> {
    db.note_execution("hide_by_profile");
    let mut out = Overloads::default();
    let mut entries: Vec<Entry> = Vec::new();
    let push = |e: Entry, entries: &mut Vec<Entry>| {
        // The same declaration seen twice keeps its strongest visibility.
        if let Some(x) = entries.iter_mut().find(|x| x.overload == e.overload) {
            if stronger(e.visibility, x.visibility) {
                x.visibility = e.visibility;
            }
        } else {
            entries.push(e);
        }
    };
    for c in candidates.iter() {
        match &c.def {
            Def::Decl(k) => {
                let signature = match decl_type(db, project, k) {
                    DeclTy::Subprogram(p)
                    | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => Some(p.signature()),
                    DeclTy::Literal(t) => Some(Signature {
                        params: Vec::new(),
                        result: Some(t),
                    }),
                    DeclTy::Untyped(_) => None,
                    _ => {
                        if !out.other.contains(&c.def) {
                            out.other.push(c.def.clone());
                        }
                        continue;
                    }
                };
                push(
                    Entry {
                        overload: Overload::Decl(k.clone()),
                        signature,
                        visibility: c.visibility,
                        explicit: true,
                    },
                    &mut entries,
                );
            }
            Def::Implicit(k) => {
                let ty = Ty::Decl(k.clone());
                for (i, op) in implicit_ops(db, project, &ty).iter().enumerate() {
                    if op.name == name {
                        push(
                            Entry {
                                overload: Overload::Implicit(ty.clone(), i as u32),
                                signature: Some(op.signature()),
                                visibility: c.visibility,
                                explicit: false,
                            },
                            &mut entries,
                        );
                    }
                }
            }
            other => {
                if !out.other.contains(other) {
                    out.other.push(other.clone());
                }
            }
        }
    }
    for (i, e) in entries.iter().enumerate() {
        let mut reason = None;
        for (j, h) in entries.iter().enumerate() {
            if i == j || e.signature.is_none() || e.signature != h.signature {
                continue;
            }
            if let Some(r) = hides(h, e) {
                reason = Some(r);
                break;
            }
        }
        match reason {
            Some(r) => out.hidden.push((e.clone(), r)),
            None => out.visible.push(e.clone()),
        }
    }
    Arc::new(out)
}

fn stronger(a: Visibility, b: Visibility) -> bool {
    match (a, b) {
        (Visibility::Direct(x), Visibility::Direct(y)) => x > y,
        (Visibility::Direct(_), Visibility::Imported) => true,
        _ => false,
    }
}

/// Whether homograph `h` hides `e`, and how.
fn hides(h: &Entry, e: &Entry) -> Option<Hidden> {
    let by = || Some(Hidden::By(h.overload.clone()));
    match (h.visibility, e.visibility) {
        (Visibility::Direct(a), Visibility::Direct(b)) if a > b => by(),
        (Visibility::Direct(a), Visibility::Direct(b)) if a == b && h.explicit && !e.explicit => {
            by()
        }
        (Visibility::Direct(_), Visibility::Imported) => by(),
        (Visibility::Imported, Visibility::Imported) => match (h.explicit, e.explicit) {
            (true, false) => by(),
            (true, true) => Some(Hidden::Conflict(h.overload.clone())),
            _ => None,
        },
        _ => None,
    }
}

/// The overload set of `name` at a place, as name resolution collects it,
/// after hiding by profile. Declarations of the place's arena and of the
/// regions around it count as direct, the deeper the region the stronger;
/// declarations that use clauses make visible count as imported.
pub fn overloads_at(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    name: &Name,
) -> Arc<Overloads> {
    let v = resolve_name_query(db, project, scope, pos, name.clone());
    let place = super::arena::table(db, scope.arena);
    let here: Arc<[crate::resolve::RegionSeg]> = place
        .region_paths
        .get(scope.region.0 as usize)
        .cloned()
        .unwrap_or_else(|| Arc::from(Vec::new()));
    let unit = scope.arena.unit();
    // A secondary unit shares the declarative region of its primary unit
    // (LRM 12.1), so their root declarations are at the same depth.
    let depth = |k: &crate::resolve::DeclKey| -> u32 {
        let own = match k.arena {
            crate::resolve::Arena::Body(_) => 2000,
            crate::resolve::Arena::Unit(u) if u == unit || extends(db, unit, u) => 1000,
            _ => 0,
        };
        own + k.region.len() as u32
    };
    let mut candidates = Vec::new();
    for d in &v.direct {
        let visibility = match d {
            Def::Decl(k) => Visibility::Direct(depth(k)),
            _ => Visibility::Direct(0),
        };
        candidates.push(Candidate {
            def: d.clone(),
            visibility,
        });
    }
    for d in &v.via_use {
        candidates.push(Candidate {
            def: d.clone(),
            visibility: Visibility::Imported,
        });
    }
    for d in &v.implicit_from {
        let (Def::Decl(k) | Def::Implicit(k)) = d else {
            continue;
        };
        // A predefined operation is direct when its type is declared in a
        // region around the place: in the place's own unit on its region
        // path, or at the root of the unit the place's unit extends.
        let enclosing = k.instance.is_none()
            && match k.arena {
                crate::resolve::Arena::Unit(u) if u == unit => here.starts_with(&k.region),
                a => a == scope.arena || (k.region.is_empty() && extends(db, unit, a.unit())),
            };
        candidates.push(Candidate {
            def: d.clone(),
            visibility: if enclosing {
                Visibility::Direct(depth(k))
            } else {
                Visibility::Imported
            },
        });
    }
    hide_by_profile(db, project, name, &candidates)
}

/// Whether `unit` is a secondary unit of `primary`.
fn extends(db: &dyn Db, unit: crate::index::UnitSource, primary: crate::index::UnitSource) -> bool {
    let (Some(a), Some(b)) = (
        crate::resolve::unit_id(db, unit),
        crate::resolve::unit_id(db, primary),
    ) else {
        return false;
    };
    (a.secondary.is_some() || a.kind == crate::index::UnitKind::PackageBody)
        && a.library == b.library
        && a.primary == b.primary
        && b.secondary.is_none()
        && b.kind != crate::index::UnitKind::PackageBody
}
