//! The element subtype of an array subtype, as `A'ELEMENT` denotes it
//! (LRM 16.2.3), with the constraints the subtype imposes on it. An array
//! constraint written after a type mark constrains the elements of the
//! subtype that mark denotes, and a subtype of a subtype keeps the
//! constraints of both (LRM 5.3.2.1, 5.3.2.2, 6.3).
//!
//! The walk follows the marks a subtype names, at most `MARKS` of them,
//! and reads declarations through a lookup the caller gives, so that the
//! type stage can use it on the declarations it is typing.
use super::model::{AliasTy, ConstraintShape, DeclTy, Subtype, Ty, TypeDef, TypeKind};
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

/// The subtype of element `name` of the record subtype `s`, with the
/// element constraints that the record constraints of `s` and of the
/// subtypes it names impose on it (LRM 5.3.3, 6.3). A subtype written as
/// an attribute is fully constrained, and so is each of its elements. None
/// where `s` is no record subtype or has no such element.
pub fn field_subtype(
    s: &Subtype,
    name: &crate::base::Name,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
) -> Option<Subtype> {
    let mut imposed: Vec<ConstraintShape> = Vec::new();
    let mut full = false;
    let field = walk(s, of_key, |c| match c {
        Some(ConstraintShape::Record(list)) => {
            if let Some((_, c)) = list.iter().find(|(n, _)| n == name) {
                imposed.push(c.clone());
            }
        }
        Some(ConstraintShape::Attribute) => full = true,
        _ => {}
    })
    .and_then(|kind| match kind {
        TypeKind::Record { fields } => fields.iter().find(|(n, _)| n == name).cloned(),
        _ => None,
    })?;
    Some(impose(field.1, imposed, full))
}

/// How deep [`fully_constrained`] reads element subtypes before it
/// answers that it cannot tell.
const DEPTH: u32 = 16;

/// Whether the subtype `s` is fully constrained (LRM 5.1): a scalar,
/// access or file subtype is; an array subtype is when an index
/// constraint, of its own or of a subtype it names, or its constrained
/// array type gives its index ranges, and its element subtype, with the
/// element constraints imposed on it, is fully constrained; a record
/// subtype is when each element subtype, with the record constraints
/// imposed on it, is (LRM 5.3.2.2, 5.3.3). None where it cannot tell: a
/// constraint written as an attribute, a mark that does not resolve, or
/// types nested past [`DEPTH`].
pub fn fully_constrained(s: &Subtype, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy) -> Option<bool> {
    fully_constrained_at(s, of_key, 0)
}

fn fully_constrained_at(
    s: &Subtype,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
    depth: u32,
) -> Option<bool> {
    if depth > DEPTH {
        return None;
    }
    if !composite(&s.base, of_key) {
        return Some(true);
    }
    let (mut index, mut attribute) = (false, false);
    let kind = walk(s, of_key, |c| match c {
        Some(ConstraintShape::Array {
            indices: Some(_), ..
        }) => index = true,
        Some(ConstraintShape::Attribute) => attribute = true,
        _ => {}
    })?;
    if attribute {
        return None;
    }
    match kind {
        TypeKind::Array { constrained, .. } => {
            if !(index || constrained) {
                return Some(false);
            }
            let element = element_subtype(s, of_key)?;
            fully_constrained_at(&element, of_key, depth + 1)
        }
        TypeKind::Record { fields } => {
            let mut all = Some(true);
            for (n, _) in fields.iter() {
                let f = field_subtype(s, n, of_key);
                match f.and_then(|f| fully_constrained_at(&f, of_key, depth + 1)) {
                    Some(false) => return Some(false),
                    None => all = None,
                    Some(true) => {}
                }
            }
            all
        }
        _ => Some(true),
    }
}

/// How many element and record element subtypes [`given`] reads.
const GIVEN: u32 = 256;

/// The index ranges that `s`, the subtypes it names and its element
/// subtypes give, at any depth, as one constraint, or None where they give
/// none: what a subtype has beyond the base type of its type (LRM 5.3.2.1,
/// 5.3.3).
pub(super) fn given(
    s: &Subtype,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
) -> Option<ConstraintShape> {
    given_at(s, of_key, &mut 0)
}

fn given_at(
    s: &Subtype,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
    read: &mut u32,
) -> Option<ConstraintShape> {
    *read += 1;
    if *read > GIVEN {
        return None;
    }
    let mut index = false;
    match walk(s, of_key, |c| {
        index |= matches!(
            c,
            Some(
                ConstraintShape::Attribute
                    | ConstraintShape::Array {
                        indices: Some(_),
                        ..
                    }
            )
        );
    })? {
        TypeKind::Array {
            indices,
            constrained,
            ..
        } => {
            let indices = (index || constrained).then_some(indices.len() as u32);
            let element = element_subtype(s, of_key).and_then(|e| given_at(&e, of_key, read));
            (indices.is_some() || element.is_some()).then(|| ConstraintShape::Array {
                indices,
                element: element.map(Box::new),
            })
        }
        TypeKind::Record { fields } => {
            let given: Vec<_> = fields
                .iter()
                .filter_map(|(n, _)| {
                    let f = field_subtype(s, n, of_key)?;
                    Some((n.clone(), given_at(&f, of_key, read)?))
                })
                .collect();
            (!given.is_empty()).then_some(ConstraintShape::Record(given))
        }
        _ => None,
    }
}

/// Walk `s` and the marks it names to the type definition, noting each
/// constraint on the way, outermost first. A subtype without a mark is the
/// base type itself, whose definition is [`base_kind`] of the declared one.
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
                    DeclTy::Type(def) => Some(base_kind(def.kind, of_key)),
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

/// The definition of the type of `s`, read through the marks it names:
/// that of its base type where `s` denotes the base type itself, as
/// [`base_kind`] gives it.
pub fn definition(s: &Subtype, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy) -> Option<TypeKind> {
    walk(s, of_key, |_| {})
}

/// The definition of the base type of a type declared as `kind`. A type
/// declaration whose array or record definition writes a constrained
/// composite element declares a subtype of an anonymous type, whose
/// element subtypes are the base types of those elements, and whose array
/// definition is unbounded even where the declared one is constrained (LRM
/// 5.3.2.1, 5.3.3).
fn base_kind(kind: TypeKind, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy) -> TypeKind {
    let mut base_of = |s: Subtype| -> Subtype {
        if composite(&s.base, of_key) {
            Subtype::of(s.base)
        } else {
            s
        }
    };
    match kind {
        TypeKind::Array {
            indices, element, ..
        } => TypeKind::Array {
            indices: indices
                .into_iter()
                .map(|i| super::model::Index {
                    unbounded: true,
                    ..i
                })
                .collect(),
            element: base_of(element),
            constrained: false,
        },
        TypeKind::Record { fields } => TypeKind::Record {
            fields: fields
                .iter()
                .map(|(n, s)| (n.clone(), base_of(s.clone())))
                .collect(),
        },
        k => k,
    }
}

/// Whether `t` is an array or record type.
fn composite(t: &Ty, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy) -> bool {
    match t {
        Ty::Decl(k) => matches!(
            of_key(k),
            DeclTy::Type(TypeDef {
                kind: TypeKind::Array { .. } | TypeKind::Record { .. },
                ..
            })
        ),
        _ => false,
    }
}

/// How many element and record element subtypes [`unconstrained`] reads
/// before it gives up and answers that the subtype is unconstrained.
const ELEMENTS: usize = 4096;

/// What [`unconstrained`] answered for subtypes it read.
pub type Unconstrained = crate::base::FastMap<Subtype, bool>;

/// Whether the subtype `s` is unconstrained, or no composite subtype at
/// all: no constraint it or a subtype it names writes gives an index range
/// or constrains an element, its type is no constrained array type, and
/// each element subtype of its type that is composite is unconstrained
/// again, at every depth and in every record element (LRM 5.1). A
/// constraint written by an attribute (`X'SUBTYPE`) is a constraint. An
/// access type is no composite type. Where a mark does not resolve, or
/// the types nest past what is read, the answer is true. `known` keeps the
/// answers for the subtypes read on the way, so that asking for each of the
/// types that nest in each other reads each once.
pub fn unconstrained(
    s: &Subtype,
    known: &mut Unconstrained,
    of_key: &mut dyn FnMut(&DeclKey) -> DeclTy,
) -> bool {
    fn gives(c: &ConstraintShape) -> bool {
        match c {
            ConstraintShape::Array {
                indices: None,
                element,
            } => element.as_deref().is_some_and(gives),
            ConstraintShape::Record(list) => list.iter().any(|(_, c)| gives(c)),
            _ => true,
        }
    }
    // Each subtype read, with the one it is an element of.
    let mut read: Vec<(Subtype, usize)> = Vec::new();
    let mut seen: crate::base::FastSet<Subtype> = crate::base::FastSet::default();
    let mut todo = vec![(s.clone(), 0)];
    while let Some((s, holder)) = todo.pop() {
        if read.len() >= ELEMENTS {
            return true;
        }
        let at = read.len();
        let constrained = match known.get(&s) {
            Some(unconstrained) => !unconstrained,
            None if !composite(&s.base, of_key) => false,
            None => {
                let mut given = false;
                let kind = walk(&s, of_key, |c| given |= c.as_ref().is_some_and(gives));
                let mut element = |e: &Subtype| {
                    if seen.insert(e.clone()) {
                        todo.push((e.clone(), at));
                    }
                };
                match kind {
                    _ if given => true,
                    Some(TypeKind::Array {
                        constrained: true, ..
                    }) => true,
                    Some(TypeKind::Array { element: e, .. }) => {
                        element(&e);
                        false
                    }
                    Some(TypeKind::Record { fields }) => {
                        fields.iter().for_each(|(_, f)| element(f));
                        false
                    }
                    _ => false,
                }
            }
        };
        read.push((s, holder));
        if constrained {
            // So is each that holds it.
            let mut at = at;
            loop {
                let (s, holder) = &read[at];
                known.insert(s.clone(), false);
                if *holder == at {
                    return false;
                }
                at = *holder;
            }
        }
    }
    known.extend(read.into_iter().map(|(s, _)| (s, true)));
    true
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
pub fn merge(old: ConstraintShape, new: ConstraintShape) -> ConstraintShape {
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
