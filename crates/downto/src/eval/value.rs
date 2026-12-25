//! Values of static evaluation.
//!
//! A scalar is an [`Value::Int`] or a [`Value::Real`]: an integer value, the
//! position number of an enumeration value (LRM 5.2.2.1) and the position
//! number of a physical value in primary units (LRM 5.2.4.1) are all
//! integers. Types travel beside values, never inside them: what an integer
//! means is decided by the type of the expression that produced it.
//!
//! Every integer type has an anonymous base type whose range the
//! implementation selects (LRM 5.2.3.1); INTEGER is 32-bit, and so is the
//! base of every integer type whose declared range fits in 32 bits. Other
//! integer types, every physical type and universal_integer are 64-bit:
//! universal operations are computed exactly in 128 bits and their operands
//! and results must lie within the widest integer type (LRM 9.5). No
//! integer operation goes through floating point and none wraps.
use std::fmt;
use std::sync::Arc;

/// A floating-point value, IEEE 754 binary64 (LRM 5.2.5.1), compared by its
/// bits so values stay `Eq` and `Hash`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Real(u64);

impl Real {
    pub fn new(value: f64) -> Self {
        // One zero: -0.0 and 0.0 are the same value of a VHDL real.
        Self(if value == 0.0 { 0 } else { value.to_bits() })
    }
    pub fn get(self) -> f64 {
        f64::from_bits(self.0)
    }
}

impl fmt::Debug for Real {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.get())
    }
}

/// The direction of a range (LRM 5.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    To,
    Downto,
}

impl Dir {
    pub fn word(self) -> &'static str {
        match self {
            Dir::To => "to",
            Dir::Downto => "downto",
        }
    }

    pub fn reversed(self) -> Self {
        match self {
            Dir::To => Dir::Downto,
            Dir::Downto => Dir::To,
        }
    }
}

/// A discrete range of position numbers: the index range of one dimension
/// of an array value, or the range of a discrete or physical subtype.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bounds {
    pub left: i64,
    pub right: i64,
    pub dir: Dir,
}

impl Bounds {
    pub fn new(left: i64, dir: Dir, right: i64) -> Self {
        Self { left, right, dir }
    }

    pub fn low(&self) -> i64 {
        match self.dir {
            Dir::To => self.left,
            Dir::Downto => self.right,
        }
    }

    pub fn high(&self) -> i64 {
        match self.dir {
            Dir::To => self.right,
            Dir::Downto => self.left,
        }
    }

    pub fn is_null(&self) -> bool {
        self.low() > self.high()
    }

    /// The number of values, 0 for a null range (LRM 16.2.3 'LENGTH).
    pub fn len(&self) -> u128 {
        if self.is_null() {
            0
        } else {
            (i128::from(self.high()) - i128::from(self.low()) + 1) as u128
        }
    }

    pub fn contains(&self, v: i64) -> bool {
        self.low() <= v && v <= self.high()
    }

    /// The offset of index value `v` from the left bound, if it belongs.
    pub fn offset(&self, v: i64) -> Option<usize> {
        if !self.contains(v) {
            return None;
        }
        let d = match self.dir {
            Dir::To => i128::from(v) - i128::from(self.left),
            Dir::Downto => i128::from(self.left) - i128::from(v),
        };
        usize::try_from(d).ok()
    }
}

/// The elements of an array value, packed by element kind: enumerations of
/// at most 256 literals in bytes, other discrete and physical elements as
/// integers, floating elements as reals, and composite elements boxed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArrayData {
    Bytes(Vec<u8>),
    Ints(Vec<i64>),
    Reals(Vec<Real>),
    Boxed(Vec<Value>),
}

/// How the elements of an array type are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Packing {
    Bytes,
    Ints,
    Reals,
    Boxed,
}

impl ArrayData {
    pub fn len(&self) -> usize {
        match self {
            Self::Bytes(v) => v.len(),
            Self::Ints(v) => v.len(),
            Self::Reals(v) => v.len(),
            Self::Boxed(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, i: usize) -> Value {
        match self {
            Self::Bytes(v) => Value::Int(i64::from(v[i])),
            Self::Ints(v) => Value::Int(v[i]),
            Self::Reals(v) => Value::Real(v[i]),
            Self::Boxed(v) => v[i].clone(),
        }
    }

    /// Replace element `i` by `value`, which fits the packing.
    pub fn set(&mut self, i: usize, value: Value) {
        match self {
            Self::Bytes(v) => v[i] = value.int().and_then(|x| u8::try_from(x).ok()).unwrap_or(0),
            Self::Ints(v) => v[i] = value.int().unwrap_or(0),
            Self::Reals(v) => v[i] = value.real().unwrap_or(Real::new(0.0)),
            Self::Boxed(v) => v[i] = value,
        }
    }

    /// The boxed element `i`, for updating a composite element in place.
    pub fn boxed_mut(&mut self, i: usize) -> Option<&mut Value> {
        match self {
            Self::Boxed(v) => v.get_mut(i),
            _ => None,
        }
    }

    /// Remove the first `n` elements.
    pub fn drop_front(&mut self, n: usize) {
        let n = n.min(self.len());
        match self {
            Self::Bytes(v) => drop(v.drain(..n)),
            Self::Ints(v) => drop(v.drain(..n)),
            Self::Reals(v) => drop(v.drain(..n)),
            Self::Boxed(v) => drop(v.drain(..n)),
        }
    }

    /// The elements as bytes, when they are packed as bytes.
    pub fn bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(v) => Some(v),
            _ => None,
        }
    }

    /// The elements `from..from + len`.
    pub fn range(&self, from: usize, len: usize) -> Self {
        match self {
            Self::Bytes(v) => Self::Bytes(v[from..from + len].to_vec()),
            Self::Ints(v) => Self::Ints(v[from..from + len].to_vec()),
            Self::Reals(v) => Self::Reals(v[from..from + len].to_vec()),
            Self::Boxed(v) => Self::Boxed(v[from..from + len].to_vec()),
        }
    }

    pub fn packing(&self) -> Packing {
        match self {
            Self::Bytes(_) => Packing::Bytes,
            Self::Ints(_) => Packing::Ints,
            Self::Reals(_) => Packing::Reals,
            Self::Boxed(_) => Packing::Boxed,
        }
    }

    /// Append the elements of `other`, packed as these are. Returns false,
    /// appending nothing, when the two are packed differently.
    pub fn append(&mut self, other: &ArrayData) -> bool {
        match (self, other) {
            (Self::Bytes(a), Self::Bytes(b)) => a.extend_from_slice(b),
            (Self::Ints(a), Self::Ints(b)) => a.extend_from_slice(b),
            (Self::Reals(a), Self::Reals(b)) => a.extend_from_slice(b),
            (Self::Boxed(a), Self::Boxed(b)) => a.extend_from_slice(b),
            _ => return false,
        }
        true
    }

    /// Pack `values`, which all fit `packing`.
    pub fn pack(packing: Packing, values: impl IntoIterator<Item = Value>) -> Self {
        let values = values.into_iter();
        match packing {
            Packing::Bytes => Self::Bytes(
                values
                    .map(|v| v.int().and_then(|i| u8::try_from(i).ok()).unwrap_or(0))
                    .collect(),
            ),
            Packing::Ints => Self::Ints(values.map(|v| v.int().unwrap_or(0)).collect()),
            Packing::Reals => {
                Self::Reals(values.map(|v| v.real().unwrap_or(Real::new(0.0))).collect())
            }
            Packing::Boxed => Self::Boxed(values.collect()),
        }
    }

    /// No elements, with room for `n` of `packing`.
    pub fn with_capacity(packing: Packing, n: usize) -> Self {
        match packing {
            Packing::Bytes => Self::Bytes(Vec::with_capacity(n)),
            Packing::Ints => Self::Ints(Vec::with_capacity(n)),
            Packing::Reals => Self::Reals(Vec::with_capacity(n)),
            Packing::Boxed => Self::Boxed(Vec::with_capacity(n)),
        }
    }

    /// Append `value`, which fits the packing.
    pub fn push(&mut self, value: Value) {
        match self {
            Self::Bytes(v) => v.push(value.int().and_then(|x| u8::try_from(x).ok()).unwrap_or(0)),
            Self::Ints(v) => v.push(value.int().unwrap_or(0)),
            Self::Reals(v) => v.push(value.real().unwrap_or(Real::new(0.0))),
            Self::Boxed(v) => v.push(value),
        }
    }

    /// Append the elements `from..from + len` of `other`, `times` times.
    /// Returns `None`, appending nothing, when `other` holds fewer
    /// elements or is packed differently.
    pub fn extend_from(
        &mut self,
        other: &Self,
        from: usize,
        len: usize,
        times: usize,
    ) -> Option<()> {
        fn rep<T: Clone>(
            to: &mut Vec<T>,
            src: &[T],
            from: usize,
            len: usize,
            times: usize,
        ) -> Option<()> {
            let s = src.get(from..from.checked_add(len)?)?;
            if let [one] = s {
                to.resize(to.len() + times, one.clone());
            } else {
                to.reserve(len.saturating_mul(times));
                for _ in 0..times {
                    to.extend_from_slice(s);
                }
            }
            Some(())
        }
        match (self, other) {
            (Self::Bytes(t), Self::Bytes(s)) => rep(t, s, from, len, times),
            (Self::Ints(t), Self::Ints(s)) => rep(t, s, from, len, times),
            (Self::Reals(t), Self::Reals(s)) => rep(t, s, from, len, times),
            (Self::Boxed(t), Self::Boxed(s)) => rep(t, s, from, len, times),
            _ => None,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = Value> + '_ {
        (0..self.len()).map(|i| self.get(i))
    }
}

/// An array value: the index range of each dimension and the elements in
/// row-major order, leftmost index first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArrayVal {
    pub dims: Vec<Bounds>,
    pub data: ArrayData,
}

impl ArrayVal {
    /// A one-dimensional array.
    pub fn one(bounds: Bounds, data: ArrayData) -> Self {
        Self {
            dims: vec![bounds],
            data,
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// An object created by an allocator, in the storage of one evaluation:
/// its slot and the generation of the slot when it was created, so that an
/// access value kept after DEALLOCATE designates nothing (LRM 5.4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ptr {
    pub slot: u32,
    pub generation: u32,
}

/// A value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Value {
    /// An integer, an enumeration position or a physical position.
    Int(i64),
    Real(Real),
    Array(Arc<ArrayVal>),
    /// The elements of a record value in the order of the record type's
    /// element declarations.
    Record(Arc<Vec<Value>>),
    /// An access value: null, or the object it designates in the storage
    /// of the evaluation that created it (LRM 5.4). Such values never
    /// outlive that evaluation: no constant has an access type or an
    /// access subelement.
    Access(Option<Ptr>),
    /// A file object of the evaluation under way, by its index there
    /// (LRM 5.5).
    File(u32),
    /// An object of a protected type of the evaluation under way, by its
    /// index there (LRM 5.6).
    Protected(u32),
}

impl Value {
    pub fn int(&self) -> Option<i64> {
        match self {
            Self::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn real(&self) -> Option<Real> {
        match self {
            Self::Real(r) => Some(*r),
            _ => None,
        }
    }

    pub fn array(&self) -> Option<&ArrayVal> {
        match self {
            Self::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn boolean(b: bool) -> Self {
        Self::Int(i64::from(b))
    }

    pub fn array1(bounds: Bounds, data: ArrayData) -> Self {
        Self::Array(Arc::new(ArrayVal::one(bounds, data)))
    }

    /// Whether the value is or contains an access value, a file object or
    /// a protected object: values of one evaluation, never kept beyond it.
    pub fn holds_object(&self) -> bool {
        match self {
            Self::Access(_) | Self::File(_) | Self::Protected(_) => true,
            Self::Array(a) => match &a.data {
                ArrayData::Boxed(v) => v.iter().any(Self::holds_object),
                _ => false,
            },
            Self::Record(r) => r.iter().any(Self::holds_object),
            Self::Int(_) | Self::Real(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_of_null_and_descending_ranges() {
        let d = Bounds::new(7, Dir::Downto, 0);
        assert_eq!((d.low(), d.high(), d.len()), (0, 7, 8));
        assert_eq!(d.offset(7), Some(0));
        assert_eq!(d.offset(0), Some(7));
        let n = Bounds::new(1, Dir::To, 0);
        assert!(n.is_null());
        assert_eq!(n.len(), 0);
        let wide = Bounds::new(i64::MIN, Dir::To, i64::MAX);
        assert_eq!(wide.len(), 1u128 << 64);
    }

    #[test]
    fn reals_have_one_zero() {
        assert_eq!(Real::new(-0.0), Real::new(0.0));
    }
}
