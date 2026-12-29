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
use super::arena::decl_type_query;
use super::implicit::implicit_ops;
use super::model::*;
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::resolve::{Def, Pos, ScopeId, candidates_at};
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
    let mut seen: FastMap<Overload, usize> = FastMap::default();
    let mut others: FastSet<Def> = FastSet::default();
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
                let signature = match decl_type_query(db, project, k.clone()) {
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
                let ty = super::implicit::implicit_type(db, project, k);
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
    for (e, hider) in entries.iter().zip(hiders(&entries)) {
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

/// Per entry, the index of the homograph that hides it, if one does.
pub(super) fn hiders(entries: &[Entry]) -> Vec<Option<usize>> {
    // Only homographs can hide each other, so candidates are grouped by
    // signature, and each group is summarised once: its deepest direct
    // declaration, the first explicit declaration at each depth, the first
    // direct and the first explicit imported declaration. Each candidate
    // then looks up its hider in constant time, so the work is linear in
    // the candidates however many homographs a group holds.
    let mut groups: FastMap<&Signature, Group> = FastMap::default();
    for (i, e) in entries.iter().enumerate() {
        if let Some(sig) = &e.signature {
            groups.entry(sig).or_default().add(i, e);
        }
    }
    let hider = |e: &Entry| groups.get(e.signature.as_ref()?)?.hider(e);
    entries.iter().map(hider).collect()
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
    explicit_at: FastMap<u32, usize>,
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

/// The overload set of `name` at a place, as name resolution collects it
/// with the visibility of each candidate ([`candidates_at`]), after hiding
/// by profile.
pub fn overloads_at(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    name: &Name,
) -> Arc<Overloads> {
    let candidates = candidates_at(db, project, scope, pos, name);
    hide_by_profile(db, project, name, &candidates)
}
