//! The element subtype of an array subtype, as `A'ELEMENT` denotes it
//! (LRM 16.2.3), with the constraints the subtype imposes on it. An array
//! constraint written after a type mark constrains the elements of the
//! subtype that mark denotes, and a subtype of a subtype keeps the
//! constraints of both (LRM 5.3.2.1, 5.3.2.2, 6.3).
//!
//! The walk follows the marks a subtype names, at most `MARKS` of them,
//! and reads declarations through a lookup the caller gives, so that the
//! type stage can use it on the declarations it is typing.
use super::model::{AliasTy, ConstraintShape, DeclTy, Subtype, Ty, TypeKind};
use crate::resolve::DeclKey;

/// How many marks a walk follows: more than any chain of subtypes of
/// subtypes a design writes, and a bound on an erroneous cycle.
const MARKS: usize = 64;

/// The element subtype of the array subtype `s`, with the element
/// constraints that `s` and the subtypes it names impose on it, the
/// outermost winning where both give an index range. A subtype written as
/// an attribute of an object (`ConstraintShape::Attribute`) is fully
/// constrained (LRM 16.2.2, 16.2.3), and so is its element subtype. None
/// where `s` is no array subtype or a mark does not resolve to one.
pub fn element_subtype(s: &Subtype, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy) -> Option<Subtype> {
    let mut imposed: Vec<ConstraintShape> = Vec::new();
    let mut full = false;
    let element = walk(s, of_key, |c| match c {
        Some(ConstraintShape::Array {
            element: Some(e), ..
        }) => imposed.push((**e).clone()),
        Some(ConstraintShape::Attribute) => full = true,
        _ => {}
    })
    .and_then(|kind| match kind {
        TypeKind::Array { element, .. } => Some(element),
        _ => None,
    })?;
    Some(impose(element, imposed, full))
}

/// Whether `s` constrains something: whether it, a subtype it names or
/// the element subtype of its array type, at any depth, writes a
/// constraint that gives an index range or a record element, or is of a
/// constrained array type. Such a subtype whose index ranges are left open
/// is partially constrained rather than unconstrained (LRM 5.1).
pub fn constrains_something(s: &Subtype, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy) -> bool {
    fn any(c: &ConstraintShape) -> bool {
        let mut c = c;
        for _ in 0..MARKS {
            match c {
                ConstraintShape::Array {
                    indices: None,
                    element: Some(e),
                } => c = e,
                ConstraintShape::Array { indices: None, .. } => return false,
                _ => return true,
            }
        }
        true
    }
    let mut s = s.clone();
    for _ in 0..MARKS {
        let mut found = false;
        let kind = walk(&s, of_key, |c| {
            if c.as_ref().is_some_and(any) {
                found = true;
            }
        });
        match kind {
            _ if found => return true,
            Some(TypeKind::Array {
                constrained: true, ..
            }) => return true,
            Some(TypeKind::Array { element, .. }) => s = element,
            _ => return false,
        }
    }
    false
}

/// Whether `s` or a subtype it names writes a record constraint for its
/// element `name`.
pub fn constrains_field(
    s: &Subtype,
    name: &crate::base::Name,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
) -> bool {
    let mut found = false;
    walk(s, of_key, |c| {
        if let Some(ConstraintShape::Record(list)) = c
            && list.iter().any(|(n, _)| n == name)
        {
            found = true;
        }
    });
    found
}

/// Walk `s` and the marks it names to the type definition, noting each
/// constraint on the way, outermost first.
fn walk(
    s: &Subtype,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
    mut note: impl FnMut(&Option<ConstraintShape>),
) -> Option<TypeKind> {
    note(&s.constraint);
    let mut mark = s.mark.clone();
    let mut base = s.base.clone();
    for _ in 0..MARKS {
        let Some(k) = mark.take() else {
            return match base {
                Ty::Decl(k) => match of_key(&k) {
                    DeclTy::Type(def) => Some(def.kind),
                    _ => None,
                },
                _ => None,
            };
        };
        match of_key(&k) {
            DeclTy::Type(def) => return Some(def.kind),
            DeclTy::Subtype(next) | DeclTy::Alias(AliasTy::Type { subtype: next, .. }) => {
                note(&next.constraint);
                mark = next.mark;
                base = next.base;
            }
            _ => return None,
        }
    }
    None
}

/// `element` with the constraints `imposed` (outermost first) imposed on
/// it, or fully constrained where `full`.
fn impose(mut element: Subtype, imposed: Vec<ConstraintShape>, full: bool) -> Subtype {
    if full {
        element.constraint = Some(ConstraintShape::Attribute);
        return element;
    }
    for c in imposed.into_iter().rev() {
        element.constraint = Some(match element.constraint.take() {
            Some(old) => merge(old, c),
            None => c,
        });
    }
    element
}

/// Constraint `new` imposed over `old`: each index range or element
/// constraint `new` gives replaces the one `old` gives, and `(open)` keeps
/// the index ranges of `old` (LRM 5.3.2.2).
fn merge(old: ConstraintShape, new: ConstraintShape) -> ConstraintShape {
    match (old, new) {
        (
            ConstraintShape::Array {
                indices: i0,
                element: e0,
            },
            ConstraintShape::Array {
                indices: i1,
                element: e1,
            },
        ) => ConstraintShape::Array {
            indices: i1.or(i0),
            element: match (e0, e1) {
                (Some(a), Some(b)) => Some(Box::new(merge(*a, *b))),
                (a, None) => a,
                (None, b) => b,
            },
        },
        (ConstraintShape::Record(mut l0), ConstraintShape::Record(l1)) => {
            for (n, c) in l1 {
                match l0.iter_mut().find(|(m, _)| *m == n) {
                    Some((_, old)) => *old = merge(old.clone(), c),
                    None => l0.push((n, c)),
                }
            }
            ConstraintShape::Record(l0)
        }
        (ConstraintShape::Attribute, _) => ConstraintShape::Attribute,
        (_, new) => new,
    }
}
