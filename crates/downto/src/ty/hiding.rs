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
//! - potentially visible subprograms and enumeration literals stay
//!   directly visible together even when they are homographs (12.4 c):
//!   which one a call means is decided by overload resolution at the call.
//!
//! Candidates without a known profile are never hidden and hide nothing.
use super::arena::decl_type;
use super::implicit::implicit_ops;
use super::model::*;
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{self, BodyId, ItemTree, RegionId};
use crate::resolve::{Arena, DeclKey, Def, Pos, RegionSeg, ScopeId, resolve_name_query};
use std::collections::{HashMap, HashSet};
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
    let mut seen: HashMap<Overload, usize> = HashMap::new();
    let mut others: HashSet<Def> = HashSet::new();
    let mut push = |e: Entry, entries: &mut Vec<Entry>| {
        // The same declaration seen twice keeps its strongest visibility.
        if let Some(&i) = seen.get(&e.overload) {
            let x = &mut entries[i];
            if stronger(e.visibility, x.visibility) {
                x.visibility = e.visibility;
            }
        } else {
            seen.insert(e.overload.clone(), entries.len());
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
                        if others.insert(c.def.clone()) {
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
                if others.insert(other.clone()) {
                    out.other.push(other.clone());
                }
            }
        }
    }
    // Only homographs can hide each other, so candidates are grouped by
    // signature, and each group is summarised once: its deepest direct
    // declaration, the first explicit declaration at each depth, the first
    // direct and the first explicit imported declaration. Each candidate
    // then looks up its hider in constant time, so the work is linear in
    // the candidates however many homographs a group holds.
    let mut groups: HashMap<&Signature, Group> = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        if let Some(sig) = &e.signature {
            groups.entry(sig).or_default().add(i, e);
        }
    }
    for e in &entries {
        let hider = e
            .signature
            .as_ref()
            .and_then(|s| groups.get(s))
            .and_then(|g| g.hider(e));
        db.note_execution("homograph_lookup");
        match hider {
            Some(j) => out
                .hidden
                .push((e.clone(), Hidden::By(entries[j].overload.clone()))),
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

/// The homographs of one signature, summarised for hiding (LRM 12.3,
/// 12.4).
#[derive(Default)]
struct Group {
    /// The first direct declaration of the deepest region, with its depth.
    deepest: Option<(u32, usize)>,
    /// The first explicit direct declaration of each depth.
    explicit_at: HashMap<u32, usize>,
    /// The first direct declaration.
    direct: Option<usize>,
    /// The first explicit imported declaration.
    explicit_imported: Option<usize>,
}

impl Group {
    fn add(&mut self, i: usize, e: &Entry) {
        match e.visibility {
            Visibility::Direct(d) => {
                if self.deepest.is_none_or(|(x, _)| d > x) {
                    self.deepest = Some((d, i));
                }
                if e.explicit {
                    self.explicit_at.entry(d).or_insert(i);
                }
                self.direct.get_or_insert(i);
            }
            Visibility::Imported => {
                if e.explicit {
                    self.explicit_imported.get_or_insert(i);
                }
            }
        }
    }

    /// The homograph that hides `e`, if any:
    ///
    /// - a declaration of a deeper region hides one of an enclosing region;
    /// - in one region an explicit declaration hides a predefined operation;
    /// - a direct declaration hides every imported homograph (12.4 a);
    /// - of imported homographs an explicit declaration hides a predefined
    ///   operation (12.4 b), and explicit ones all stay visible (12.4 c).
    fn hider(&self, e: &Entry) -> Option<usize> {
        match e.visibility {
            Visibility::Direct(b) => match self.deepest {
                Some((a, j)) if a > b => Some(j),
                _ if !e.explicit => self.explicit_at.get(&b).copied(),
                _ => None,
            },
            Visibility::Imported => self.direct.or(if e.explicit {
                None
            } else {
                self.explicit_imported
            }),
        }
    }
}

/// The overload set of `name` at a place, as name resolution collects it,
/// after hiding by profile. Declarations of the regions around the place
/// count as direct, ranked by how deeply their region is nested: the
/// region path within the arena plus the nesting of the arena's body in
/// the bodies and regions around it. Declarations that use clauses make
/// visible count as imported.
pub fn overloads_at(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    name: &Name,
) -> Arc<Overloads> {
    let v = resolve_name_query(db, project, scope, pos, name.clone());
    let frames = frames(db, scope);
    let unit = scope.arena.unit();
    let depth = |k: &DeclKey| arena_depth(db, k.arena, 0) + k.region.len() as u32;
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
        // region around the place, or at the root of the unit the place's
        // unit extends.
        let enclosing = k.instance.is_none()
            && (frames
                .iter()
                .any(|(a, path)| *a == k.arena && path.starts_with(&k.region))
                || matches!(k.arena, Arena::Unit(p)
                    if k.region.is_empty() && extends(db, unit, p)));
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

/// The region path of `region` in `arena`.
fn region_path(db: &dyn Db, arena: Arena, region: RegionId) -> Arc<[RegionSeg]> {
    super::arena::table(db, arena)
        .region_paths
        .get(region.0 as usize)
        .cloned()
        .unwrap_or_else(|| Arc::from(Vec::new()))
}

/// Where the local declarations of a body continue: the arena and region
/// that enclose them, as name resolution chains them. None for a unit and
/// for the concurrent statement part, whose declarations are the unit's.
fn body_parent(db: &dyn Db, arena: Arena) -> Option<(Arena, RegionId)> {
    let Arena::Body(b) = arena else {
        return None;
    };
    let scope = hir::body_scope(db, b);
    let u = b.unit();
    let parent = scope.parent.map_or(Arena::Unit(u), Arena::Body);
    let region = match (b, scope.decl) {
        (BodyId::Concurrent(_), _) => return None,
        (BodyId::Process(_, ast), Some(_)) => {
            tree_of(db, parent, |t| t.region_of_ast(ast)).unwrap_or(scope.region)
        }
        (BodyId::Subprogram(..), Some(d)) => {
            tree_of(db, parent, |t| t.decl(d).region).unwrap_or(scope.region)
        }
        _ => scope.region,
    };
    Some((parent, region))
}

fn tree_of<T>(db: &dyn Db, arena: Arena, f: impl FnOnce(&ItemTree) -> T) -> T {
    match arena {
        Arena::Unit(u) => f(&hir::item_tree(db, u)),
        Arena::Body(b) => f(&hir::body(db, b).locals),
    }
}

/// How deeply the root of an arena is nested: zero for a unit, and for a
/// body one more than the depth of the region its declarations continue.
fn arena_depth(db: &dyn Db, arena: Arena, guard: u32) -> u32 {
    match body_parent(db, arena) {
        Some((parent, region)) if guard < 256 => {
            arena_depth(db, parent, guard + 1) + region_path(db, parent, region).len() as u32 + 1
        }
        _ => 0,
    }
}

/// The arenas and region paths around a place, innermost first.
fn frames(db: &dyn Db, scope: ScopeId) -> Vec<(Arena, Arc<[RegionSeg]>)> {
    let mut out = vec![(scope.arena, region_path(db, scope.arena, scope.region))];
    let mut arena = scope.arena;
    while let Some((parent, region)) = body_parent(db, arena) {
        if out.len() > 256 {
            break;
        }
        out.push((parent, region_path(db, parent, region)));
        arena = parent;
    }
    if let Arena::Body(BodyId::Concurrent(u)) = arena {
        out.push((Arena::Unit(u), Arc::from(Vec::new())));
    }
    out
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
