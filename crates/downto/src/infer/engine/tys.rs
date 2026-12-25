//! A set of types in the order they were found. Most expressions have one
//! candidate type, which is kept in place; a longer set is shared by its
//! copies, and one of many types is indexed, so that building the set of a
//! heavily overloaded name, copying it and looking types up in it cost time
//! linear in its size.
use super::Ty;
use crate::base::FastSet;
use std::hash::Hash;
use std::ops::Deref;
use std::rc::Rc;

/// From how many members on a list is indexed.
pub(super) const INDEXED: usize = 16;

#[derive(Debug, Clone, Default)]
pub(in crate::infer) enum Tys<T = Ty> {
    #[default]
    None,
    One(T),
    Many(Rc<Many<T>>),
}

#[derive(Debug, Clone, Default)]
pub(in crate::infer) struct Many<T> {
    list: Vec<T>,
    /// The types of `list`, once there are [`INDEXED`].
    index: FastSet<T>,
}

impl<T: Clone + Eq + Hash> Tys<T> {
    pub(in crate::infer) fn contains(&self, t: &T) -> bool {
        match self {
            Tys::Many(m) if !m.index.is_empty() => m.index.contains(t),
            _ => self.iter().any(|x| x == t),
        }
    }

    /// Add `t`, unless the set has it.
    pub(in crate::infer) fn insert(&mut self, t: &T) {
        if self.contains(t) {
            return;
        }
        match self {
            Tys::None => *self = Tys::One(t.clone()),
            Tys::One(x) => {
                *self = Tys::Many(Rc::new(Many {
                    list: vec![x.clone(), t.clone()],
                    index: FastSet::default(),
                }));
            }
            Tys::Many(m) => {
                let m = Rc::make_mut(m);
                m.list.push(t.clone());
                if !m.index.is_empty() {
                    m.index.insert(t.clone());
                } else if m.list.len() >= INDEXED {
                    m.index = m.list.iter().cloned().collect();
                }
            }
        }
    }
}

impl<T> Deref for Tys<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        match self {
            Tys::None => &[],
            Tys::One(t) => std::slice::from_ref(t),
            Tys::Many(m) => &m.list,
        }
    }
}

impl<T: Clone + Eq + Hash> FromIterator<T> for Tys<T> {
    fn from_iter<I: IntoIterator<Item = T>>(types: I) -> Self {
        let mut out = Tys::None;
        for t in types {
            out.insert(&t);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local!(static COMPARED: Cell<usize> = const { Cell::new(0) });

    #[derive(Debug, Clone, Eq)]
    struct Member(usize);

    impl PartialEq for Member {
        fn eq(&self, other: &Self) -> bool {
            COMPARED.set(COMPARED.get() + 1);
            self.0 == other.0
        }
    }

    impl Hash for Member {
        fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
            self.0.hash(h);
        }
    }

    /// A set keeps each member once, in the order found, whatever its size,
    /// a copy is a set of its own, and building a set compares a bounded
    /// number of members for each it is given.
    #[test]
    fn a_set_of_any_size_is_ordered_and_built_in_linear_time() {
        for n in [0, 1, 2, INDEXED - 1, INDEXED, INDEXED + 1, 10_000] {
            COMPARED.set(0);
            let twice = (0..n).chain(0..n).map(|i| Member(n - i));
            let set: Tys<Member> = twice.collect();
            assert!(COMPARED.get() <= 2 * n * INDEXED, "{n}: {}", COMPARED.get());
            let found: Vec<usize> = set.iter().map(|m| m.0).collect();
            assert_eq!(found, (1..=n).rev().collect::<Vec<_>>());
            assert!(!set.contains(&Member(0)));
            let mut copy = set.clone();
            copy.insert(&Member(0));
            assert!(copy.contains(&Member(0)) && !set.contains(&Member(0)));
            assert_eq!((copy.len(), set.len()), (n + 1, n));
        }
    }
}
