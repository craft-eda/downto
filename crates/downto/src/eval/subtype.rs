//! Evaluated subtypes: the ranges and index ranges of the subtypes that
//! static evaluation computes (LRM 5.2, 5.3.2), beside the values they
//! constrain.
use super::Stop;
use super::value::{Bounds, Dir, Packing, Real, Value};
use crate::base::{FastMap, FastSet};
use crate::ty::Ty;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// The class of a scalar type, with what static evaluation needs of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// An enumeration type of this many literals.
    Enum(u32),
    Int,
    Phys,
    Real,
}

/// A bound of a scalar range: a position number or a floating value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Num {
    I(i64),
    R(Real),
}

impl Num {
    pub fn value(self) -> Value {
        match self {
            Num::I(i) => Value::Int(i),
            Num::R(r) => Value::Real(r),
        }
    }

    pub fn of(v: &Value) -> Option<Num> {
        match v {
            Value::Int(i) => Some(Num::I(*i)),
            Value::Real(r) => Some(Num::R(*r)),
            _ => None,
        }
    }

    /// Whether `self <= other`; integers and reals never compare.
    fn le(self, other: Num) -> bool {
        match (self, other) {
            (Num::I(a), Num::I(b)) => a <= b,
            (Num::R(a), Num::R(b)) => a.get() <= b.get(),
            _ => false,
        }
    }
}

/// A scalar range (LRM 5.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Range {
    pub left: Num,
    pub right: Num,
    pub dir: Dir,
}

impl Range {
    pub fn ints(left: i64, dir: Dir, right: i64) -> Self {
        Self {
            left: Num::I(left),
            right: Num::I(right),
            dir,
        }
    }

    pub fn low(&self) -> Num {
        match self.dir {
            Dir::To => self.left,
            Dir::Downto => self.right,
        }
    }

    pub fn high(&self) -> Num {
        match self.dir {
            Dir::To => self.right,
            Dir::Downto => self.left,
        }
    }

    pub fn is_null(&self) -> bool {
        !self.low().le(self.high())
    }

    /// Whether `v` belongs to the range: low <= v <= high (LRM 5.2.1).
    pub fn contains(&self, v: &Value) -> bool {
        match Num::of(v) {
            Some(n) => self.low().le(n) && n.le(self.high()),
            None => false,
        }
    }

    /// The range as index bounds, for a discrete or physical range.
    pub fn bounds(&self) -> Option<Bounds> {
        match (self.left, self.right) {
            (Num::I(l), Num::I(r)) => Some(Bounds::new(l, self.dir, r)),
            _ => None,
        }
    }
}

/// A scalar subtype: its base type, its class and its range.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Scalar {
    /// The name of the declared subtype, for messages.
    pub name: Option<crate::base::Name>,
    pub ty: Ty,
    pub kind: Kind,
    pub range: Range,
}

/// An array subtype: the index subtypes of its base type, its index ranges
/// when constrained, and its element subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArraySub {
    pub name: Option<crate::base::Name>,
    pub ty: Ty,
    pub index: Vec<Scalar>,
    pub bounds: Option<Vec<Bounds>>,
    pub element: Sub,
    /// [`Sub::levels`].
    pub levels: u32,
}

/// A record subtype: the subtype of each element, in the order of the
/// element declarations (LRM 5.3.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RecordSub {
    pub name: Option<crate::base::Name>,
    pub ty: Ty,
    pub fields: Vec<(crate::base::Name, Sub)>,
    /// [`Sub::levels`].
    pub levels: u32,
}

impl RecordSub {
    pub fn field(&self, name: &crate::base::Name) -> Option<usize> {
        self.fields.iter().position(|(n, _)| n == name)
    }
}

/// An evaluated subtype. The subtypes an array or record is made of are
/// shared: a record type with two elements of a generic type whose actual is
/// a record type of the same kind, and so on, has twice the parts at each
/// level but one more subtype. A walk over a subtype therefore looks at each
/// distinct one once, with [`Sub::any`], [`Pairs`] or a memo of its own.
#[derive(Debug, Clone)]
pub enum Sub {
    Scalar(Arc<Scalar>),
    Array(Arc<ArraySub>),
    Record(Arc<RecordSub>),
    /// An access, file or protected subtype: static evaluation produces
    /// no values of these types.
    Other(Arc<Opaque>),
}

/// An access, file or protected subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Opaque {
    pub ty: Ty,
    /// The designated subtype with the constraint of an access subtype that
    /// has one, or why it is not evaluated (LRM 5.4.1). No error is reported
    /// for it.
    pub designated: Option<Result<Sub, Stop>>,
}

/// The pairs of composite subtypes that a walk over two subtypes side by side
/// has met. The subtypes outlive the walk, so their addresses tell them apart.
#[derive(Default)]
pub struct Pairs(FastSet<(usize, usize)>);

impl Pairs {
    /// What tells the pair of `a` and `b` from others; none for a pair that is
    /// not worth remembering.
    pub fn key(a: &Sub, b: &Sub) -> Option<(usize, usize)> {
        (a.nests() && b.nests()).then(|| (a.address(), b.address()))
    }

    /// How many pairs have been met.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether `a` and `b` have not been met together before.
    pub fn first(&mut self, a: &Sub, b: &Sub) -> bool {
        Self::key(a, b).is_none_or(|k| self.0.insert(k))
    }

    fn same(&mut self, a: &Sub, b: &Sub) -> bool {
        match (a, b) {
            (Sub::Scalar(x), Sub::Scalar(y)) => x == y,
            (Sub::Other(x), Sub::Other(y)) => x == y,
            (Sub::Array(x), Sub::Array(y)) => {
                Arc::ptr_eq(x, y)
                    || !self.first(a, b)
                    || (x.name == y.name
                        && x.ty == y.ty
                        && x.index == y.index
                        && x.bounds == y.bounds
                        && self.same(&x.element, &y.element))
            }
            (Sub::Record(x), Sub::Record(y)) => {
                Arc::ptr_eq(x, y)
                    || !self.first(a, b)
                    || (x.name == y.name
                        && x.ty == y.ty
                        && x.fields.len() == y.fields.len()
                        && x.fields
                            .iter()
                            .zip(&y.fields)
                            .all(|((n, s), (m, t))| n == m && self.same(s, t)))
            }
            _ => false,
        }
    }
}

/// The numbers of scalar subelements of the subtypes a walk meets.
#[derive(Default)]
pub struct Sizes(FastMap<usize, Option<u64>>);

impl Sizes {
    /// [`Sub::scalars`] of `s`.
    pub fn of(&mut self, s: &Sub) -> Option<u64> {
        let nests = s.nests();
        if nests && let Some(n) = self.0.get(&s.address()) {
            return *n;
        }
        let n = match s {
            Sub::Scalar(_) => Some(1),
            Sub::Array(a) => self.array(a),
            Sub::Record(r) => r
                .fields
                .iter()
                .try_fold(0u64, |n, (_, f)| n.checked_add(self.of(f)?)),
            Sub::Other(_) => None,
        };
        if nests {
            self.0.insert(s.address(), n);
        }
        n
    }

    fn array(&mut self, a: &ArraySub) -> Option<u64> {
        let element = self.of(&a.element)?;
        let mut bounds = a.bounds.as_ref()?.iter();
        bounds.try_fold(element, |n, b| n.checked_mul(u64::try_from(b.len()).ok()?))
    }
}

impl PartialEq for Sub {
    fn eq(&self, o: &Self) -> bool {
        Pairs::default().same(self, o)
    }
}

impl Eq for Sub {}

/// The most composite subtypes the hash of a subtype reads: those behind them
/// are left to the comparison.
const HASHED: usize = 64;

impl Hash for Sub {
    fn hash<H: Hasher>(&self, state: &mut H) {
        fn walk<H: Hasher>(s: &Sub, left: &mut usize, state: &mut H) {
            std::mem::discriminant(s).hash(state);
            match s {
                Sub::Scalar(s) => s.hash(state),
                Sub::Other(t) => t.hash(state),
                Sub::Array(_) | Sub::Record(_) if *left == 0 => {}
                Sub::Array(a) => {
                    *left -= 1;
                    (&a.name, &a.ty, &a.index, &a.bounds).hash(state);
                    walk(&a.element, left, state);
                }
                Sub::Record(r) => {
                    *left -= 1;
                    (&r.name, &r.ty, r.fields.len()).hash(state);
                    for (n, f) in &r.fields {
                        n.hash(state);
                        walk(f, left, state);
                    }
                }
            }
        }
        walk(self, &mut { HASHED }, state);
    }
}

impl Sub {
    /// Whether it is a composite subtype made of composite subtypes: one a
    /// walk can reach in more ways than it has elements.
    fn nests(&self) -> bool {
        let composite = |s: &Sub| matches!(s, Sub::Array(_) | Sub::Record(_));
        match self {
            Sub::Array(a) => composite(&a.element),
            Sub::Record(r) => r.fields.iter().any(|(_, f)| composite(f)),
            _ => false,
        }
    }

    /// Where its data is, which tells it from other subtypes of a walk.
    pub fn address(&self) -> usize {
        match self {
            Sub::Scalar(s) => Arc::as_ptr(s) as usize,
            Sub::Array(a) => Arc::as_ptr(a) as usize,
            Sub::Record(r) => Arc::as_ptr(r) as usize,
            Sub::Other(t) => Arc::as_ptr(t) as usize,
        }
    }

    /// Whether `f` holds for this subtype or for one it is made of.
    pub fn any(&self, f: impl Fn(&Sub) -> bool) -> bool {
        fn walk(s: &Sub, seen: &mut FastSet<usize>, f: &impl Fn(&Sub) -> bool) -> bool {
            if s.nests() && !seen.insert(s.address()) {
                return false;
            }
            f(s) || match s {
                Sub::Array(a) => walk(&a.element, seen, f),
                Sub::Record(r) => r.fields.iter().any(|(_, x)| walk(x, seen, f)),
                Sub::Scalar(_) | Sub::Other(_) => false,
            }
        }
        walk(self, &mut FastSet::default(), &f)
    }

    /// The number of scalar subelements of an object of the subtype, if its
    /// constraints are known.
    pub fn scalars(&self) -> Option<u64> {
        Sizes::default().of(self)
    }

    /// An access, file or protected subtype without a constraint.
    pub fn opaque(ty: Ty) -> Self {
        Sub::Other(Arc::new(Opaque {
            ty,
            designated: None,
        }))
    }

    /// A scalar subtype.
    pub fn of_scalar(s: Scalar) -> Self {
        Sub::Scalar(Arc::new(s))
    }

    pub fn ty(&self) -> &Ty {
        match self {
            Sub::Scalar(s) => &s.ty,
            Sub::Array(a) => &a.ty,
            Sub::Record(r) => &r.ty,
            Sub::Other(o) => &o.ty,
        }
    }

    pub fn scalar(&self) -> Option<&Scalar> {
        match self {
            Sub::Scalar(s) => Some(s),
            _ => None,
        }
    }

    pub fn array(&self) -> Option<&ArraySub> {
        match self {
            Sub::Array(a) => Some(a),
            _ => None,
        }
    }

    /// How many composite subtypes deep it nests: 0 for a scalar.
    pub fn levels(&self) -> u32 {
        match self {
            Sub::Scalar(_) | Sub::Other(_) => 0,
            Sub::Array(a) => a.levels,
            Sub::Record(r) => r.levels,
        }
    }

    /// How arrays of elements of this subtype are stored.
    pub fn packing(&self) -> Packing {
        match self {
            Sub::Scalar(s) if matches!(s.kind, Kind::Enum(n) if n <= 256) => Packing::Bytes,
            Sub::Scalar(s) if s.kind == Kind::Real => Packing::Reals,
            Sub::Scalar(_) => Packing::Ints,
            _ => Packing::Boxed,
        }
    }

    /// The array subtype with these index ranges.
    pub fn constrained(a: &ArraySub, dims: Vec<Bounds>) -> Sub {
        Sub::Array(Arc::new(ArraySub {
            name: None,
            ty: a.ty.clone(),
            index: a.index.clone(),
            bounds: Some(dims),
            element: a.element.clone(),
            levels: a.levels,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_contain_by_low_and_high() {
        let r = Range::ints(7, Dir::Downto, 0);
        assert!(r.contains(&Value::Int(0)) && r.contains(&Value::Int(7)));
        assert!(!r.contains(&Value::Int(8)));
        assert!(Range::ints(1, Dir::To, 0).is_null());
        let f = Range {
            left: Num::R(Real::new(0.0)),
            right: Num::R(Real::new(1.0)),
            dir: Dir::To,
        };
        assert!(f.contains(&Value::Real(Real::new(0.5))));
        assert!(!f.contains(&Value::Real(Real::new(1.5))));
        assert!(!f.contains(&Value::Int(0)));
    }

    /// A record of two elements of the record one level below, `n` levels
    /// over a scalar of the range 0 to `high`: 2 to the power of `n` scalars.
    fn doubled(n: usize, high: i64) -> Sub {
        let ty = Ty::Error;
        let mut sub = Sub::of_scalar(Scalar {
            name: None,
            ty: ty.clone(),
            kind: Kind::Int,
            range: Range::ints(0, Dir::To, high),
        });
        for _ in 0..n {
            sub = Sub::Record(Arc::new(RecordSub {
                name: None,
                ty: ty.clone(),
                fields: ["a", "b"]
                    .map(|f| (crate::base::Name::new(f), sub.clone()))
                    .to_vec(),
                levels: sub.levels() + 1,
            }));
        }
        sub
    }

    /// Every walk over a subtype visits each part it shares once: the
    /// number of parts remembered is that of the levels, and equality and
    /// hash do not depend on which parts are shared.
    #[test]
    fn a_walk_visits_a_shared_part_once() {
        for n in [10, 20, 40] {
            let (a, b) = (doubled(n, 7), doubled(n, 7));
            let mut pairs = Pairs::default();
            assert!(pairs.same(&a, &b));
            // The innermost record holds scalars alone.
            assert_eq!(pairs.0.len(), n - 1);
            let mut sizes = Sizes::default();
            assert_eq!(sizes.of(&a), Some(1 << n));
            assert_eq!(sizes.0.len(), n - 1);
            let visited = std::cell::Cell::new(0);
            assert!(!a.any(|_| {
                visited.set(visited.get() + 1);
                false
            }));
            // Each record, and both scalars of the innermost for each of the
            // two ways to it.
            assert!(visited.get() <= n + 5, "{} of {n}", visited.get());
        }
        // Beyond 64 bits.
        assert_eq!(doubled(100, 7).scalars(), None);
        assert_ne!(doubled(100, 7), doubled(100, 8));
        assert_ne!(doubled(100, 7), doubled(99, 7));
        let hash = |s: &Sub| {
            let mut h = std::hash::DefaultHasher::new();
            s.hash(&mut h);
            h.finish()
        };
        assert_eq!(hash(&doubled(100, 7)), hash(&doubled(100, 7)));
        assert_ne!(hash(&doubled(3, 7)), hash(&doubled(3, 8)));
    }
}
