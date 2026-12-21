//! Evaluated subtypes: the ranges and index ranges of the subtypes that
//! static evaluation computes (LRM 5.2, 5.3.2), beside the values they
//! constrain.
use super::value::{Bounds, Dir, Packing, Real, Value};
use crate::ty::Ty;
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
}

/// A record subtype: the subtype of each element, in the order of the
/// element declarations (LRM 5.3.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RecordSub {
    pub name: Option<crate::base::Name>,
    pub ty: Ty,
    pub fields: Vec<(crate::base::Name, Sub)>,
}

impl RecordSub {
    pub fn field(&self, name: &crate::base::Name) -> Option<usize> {
        self.fields.iter().position(|(n, _)| n == name)
    }
}

/// An evaluated subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Sub {
    Scalar(Arc<Scalar>),
    Array(Arc<ArraySub>),
    Record(Arc<RecordSub>),
    /// An access, file or protected subtype: static evaluation produces
    /// no values of these types.
    Other(Arc<Ty>),
}

impl Sub {
    /// A scalar subtype.
    pub fn of_scalar(s: Scalar) -> Self {
        Sub::Scalar(Arc::new(s))
    }

    pub fn ty(&self) -> &Ty {
        match self {
            Sub::Scalar(s) => &s.ty,
            Sub::Array(a) => &a.ty,
            Sub::Record(r) => &r.ty,
            Sub::Other(t) => t,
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
}
