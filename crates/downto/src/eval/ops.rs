//! The kernels of the predefined operations (LRM 9.2), shared by every
//! evaluator: checked integer and physical arithmetic, floating-point
//! arithmetic, comparison, the logical, shift, matching and concatenation
//! operators, and conversions.
//!
//! Integer arithmetic is exact: operands are widened to 128 bits and every
//! result is checked against the range of the base type the operation
//! belongs to, so no result wraps and none goes through floating point.
use super::value::{ArrayData, ArrayVal, Bounds, Dir, Packing, Real, Value};
use std::cmp::Ordering;
use std::sync::Arc;

/// Why an operation has no result. The evaluator attaches the expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub code: &'static str,
    pub message: String,
}

/// Diagnostic codes of static evaluation (DT04xx).
pub mod code {
    /// A value that does not belong to the subtype it must belong to.
    pub const RANGE: &str = "DT0400";
    /// Arrays whose lengths must match and do not.
    pub const LENGTH: &str = "DT0401";
    /// Division, `mod` or `rem` by zero.
    pub const DIVISION: &str = "DT0402";
    /// A result that is not a value of its type.
    pub const OVERFLOW: &str = "DT0403";
    /// A negative exponent of an integer.
    pub const EXPONENT: &str = "DT0404";
    /// A predefined attribute whose restriction its argument breaks.
    pub const ATTRIBUTE: &str = "DT0405";
    /// An index or slice outside the index range of its prefix.
    pub const INDEX: &str = "DT0406";
    /// A warning: a '-' operand of a matching ordering operator of
    /// STD_ULOGIC.
    pub const DONT_CARE: &str = "DT0407";
    /// An assertion violation or report of severity FAILURE during an
    /// interpreted call.
    pub const FAILURE: &str = "DT0411";
    /// A warning: an interpreted call stopped at a limit.
    pub const LIMIT: &str = "DT0408";
    /// A function that completed without a return statement.
    pub const NO_RETURN: &str = "DT0409";
    /// Subaggregates of a multidimensional aggregate with different index
    /// ranges.
    pub const BOUNDS: &str = "DT0410";
    /// A warning: an assertion violation or report of severity ERROR
    /// during an interpreted call.
    pub const ERROR_REPORT: &str = "DT0412";
    /// A call of a subprogram whose body is certainly not elaborated yet.
    pub const EARLY: &str = "DT0413";
    /// A warning: while library packages are elaborated, a read of a
    /// deferred constant before the package body that holds its full
    /// declaration, on a cycle of package bodies, where that body gives the
    /// value; the result is not defined, so the read has no value (LRM
    /// 4.8, 14.2).
    pub const DEFERRED_EARLY: &str = "DT0468";
    /// A warning: while a block is elaborated, a read of a deferred
    /// constant whose full declaration elaboration gives no value, or a call
    /// of a subprogram of a package instance that needs the block that
    /// declares the instance, from another one: the value stays unknown.
    pub const NOT_ELABORATED: &str = "DT0470";
    /// An index of an array aggregate given by no choice or by more than
    /// one.
    pub const COVERAGE: &str = "DT0414";
    /// A choice, or a positional element, outside the index range that the
    /// context gives an aggregate with others.
    pub const OUTSIDE: &str = "DT0415";
    /// A range choice whose direction differs from the direction of the
    /// aggregate's index range.
    pub const DIRECTION: &str = "DT0416";
    /// A null range choice beside another choice or association.
    pub const NULL_CHOICE: &str = "DT0417";
    /// Warning: an expression typing deferred at its nesting limit or the
    /// candidate budget of its arena, which is therefore not evaluated.
    pub const TYPING_LIMIT: &str = "DT0418";
    /// The scalar subtype indication of an object alias with other bounds
    /// or another direction than the subtype of its object (LRM 6.6.2).
    pub const ALIAS_VIEW: &str = "DT0419";
    /// A process with `all` that is a parent of a subprogram of another design
    /// unit that reads a signal other than a parameter (LRM 11.3).
    pub const PARENT_READS: &str = "DT0420";
    /// A null access value as the prefix of a name (LRM 8.1).
    pub const NULL_ACCESS: &str = "DT0450";
    /// A file operation the text makes an error: one on a file that is
    /// not open or open in the other mode, a READ at the end of the file,
    /// a FILE_OPEN of the first form that does not succeed (LRM 5.5.2),
    /// READLINE, WRITELINE or TEE on such a file (LRM 16.4).
    pub const FILE: &str = "DT0451";
    /// A READ, OREAD or HREAD of TEXTIO without a GOOD parameter that
    /// cannot read its value from the line (LRM 16.4).
    pub const TEXT_READ: &str = "DT0452";
    /// A UNIT parameter of TO_STRING or of WRITE for TIME that is no unit
    /// of TIME (LRM 5.2.6, 16.4).
    pub const UNIT: &str = "DT0453";
}

impl Fault {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn overflow(what: &str) -> Self {
        Self::new(
            code::OVERFLOW,
            format!("the result of {what} is not a value of its type"),
        )
    }

    fn division() -> Self {
        Self::new(code::DIVISION, "division by zero")
    }
}

pub type Out<T> = Result<T, Fault>;

/// The range of a 64-bit base type.
pub const I64: (i64, i64) = (i64::MIN, i64::MAX);
/// The range of a 32-bit base type, such as INTEGER's.
pub const I32: (i64, i64) = (i32::MIN as i64, i32::MAX as i64);

/// `v` as a value of a base type of range `base`.
pub fn fit(v: i128, base: (i64, i64), what: &str) -> Out<i64> {
    if v < i128::from(base.0) || v > i128::from(base.1) {
        Err(Fault::overflow(what))
    } else {
        Ok(v as i64)
    }
}

/// An arithmetic operator of an integer type (LRM 9.2.5 to 9.2.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arith {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Rem,
    Pow,
}

impl Arith {
    pub fn word(self) -> &'static str {
        match self {
            Arith::Add => "\"+\"",
            Arith::Sub => "\"-\"",
            Arith::Mul => "\"*\"",
            Arith::Div => "\"/\"",
            Arith::Mod => "\"mod\"",
            Arith::Rem => "\"rem\"",
            Arith::Pow => "\"**\"",
        }
    }
}

/// An integer operation on values of a type of base range `base`.
///
/// Division truncates toward zero, `rem` takes the sign of the left
/// operand and `mod` the sign of the right (LRM 9.2.7); a negative exponent
/// is an error for an integer (LRM 9.2.8).
pub fn int(op: Arith, a: i64, b: i64, base: (i64, i64)) -> Out<i64> {
    let (x, y) = (i128::from(a), i128::from(b));
    let what = op.word();
    let v = match op {
        Arith::Add => x + y,
        Arith::Sub => x - y,
        Arith::Mul => x * y,
        Arith::Div | Arith::Rem | Arith::Mod if y == 0 => return Err(Fault::division()),
        Arith::Div => x / y,
        Arith::Rem => x % y,
        Arith::Mod => {
            let r = x % y;
            if r != 0 && (r < 0) != (y < 0) {
                r + y
            } else {
                r
            }
        }
        Arith::Pow => return int_pow(a, b, base),
    };
    fit(v, base, what)
}

fn int_pow(a: i64, e: i64, base: (i64, i64)) -> Out<i64> {
    if e < 0 {
        return Err(Fault::new(
            code::EXPONENT,
            format!(
                "exponent {e} of an integer is negative; only a floating-point value may be raised to a negative power"
            ),
        ));
    }
    let what = "\"**\"";
    let (mut result, mut b, mut e) = (1i128, i128::from(a), e as u64);
    let inside = |v: i128| v >= i128::from(base.0) && v <= i128::from(base.1);
    while e > 0 {
        if e & 1 == 1 {
            result = result.checked_mul(b).ok_or(Fault::overflow(what))?;
            // The partial products of repeated multiplication only grow
            // in magnitude, so one outside the base range stays outside.
            if !inside(result) {
                return Err(Fault::overflow(what));
            }
        }
        e >>= 1;
        if e > 0 {
            b = b.checked_mul(b).ok_or(Fault::overflow(what))?;
        }
    }
    fit(result, base, what)
}

/// `-a` and `abs a` of an integer type.
pub fn int_neg(a: i64, base: (i64, i64)) -> Out<i64> {
    fit(-i128::from(a), base, "\"-\"")
}

pub fn int_abs(a: i64, base: (i64, i64)) -> Out<i64> {
    fit(i128::from(a).abs(), base, "\"abs\"")
}

fn finite(v: f64, what: &str) -> Out<Real> {
    if v.is_finite() {
        Ok(Real::new(v))
    } else {
        Err(Fault::overflow(what))
    }
}

/// A floating-point operation (LRM 9.2.5, 9.2.7, 9.2.8). A result that is
/// not finite is not a value of any floating type.
pub fn real(op: Arith, a: f64, b: f64) -> Out<Real> {
    let what = op.word();
    match op {
        Arith::Add => finite(a + b, what),
        Arith::Sub => finite(a - b, what),
        Arith::Mul => finite(a * b, what),
        Arith::Div if b == 0.0 => Err(Fault::division()),
        Arith::Div => finite(a / b, what),
        Arith::Mod | Arith::Rem | Arith::Pow => Err(Fault::overflow(what)),
    }
}

/// `a ** e` of a floating type: repeated multiplication, the reciprocal
/// for a negative exponent, one for a zero exponent (LRM 9.2.8). Computed
/// by squaring, which the clause allows as exponentiation of a floating
/// value is approximate.
pub fn real_pow(a: f64, e: i64) -> Out<Real> {
    if e == 0 {
        return Ok(Real::new(1.0));
    }
    if a == 0.0 {
        if e < 0 {
            return Err(Fault::division());
        }
        return Ok(Real::new(0.0));
    }
    // The repeated multiplication of 9.2.8 on a significand in [1, 2) with
    // the power of two kept apart: each product rounds as the plain
    // product would, but no intermediate overflows or underflows, so
    // `2.0 ** (-1074)` is the smallest subnormal rather than 1 / infinity.
    let (mut rm, mut rk) = (1.0f64, 0i64);
    let (mut bm, mut bk) = split(a);
    let mut n = e.unsigned_abs();
    while n > 0 {
        if n & 1 == 1 {
            let (m, k) = split(rm * bm);
            (rm, rk) = (m, k + rk + bk);
        }
        n >>= 1;
        if n > 0 {
            let (m, k) = split(bm * bm);
            (bm, bk) = (m, k + 2 * bk);
        }
    }
    if e < 0 {
        let (m, k) = split(1.0 / rm);
        (rm, rk) = (m, k - rk);
    }
    finite(scale(rm, rk), "\"**\"")
}

/// A finite non-zero `x` as `m * 2^k` with `|m|` in [1, 2).
fn split(x: f64) -> (f64, i64) {
    let (x, shift) = if x.abs() < f64::MIN_POSITIVE {
        (x * 2f64.powi(64), -64)
    } else {
        (x, 0)
    };
    let bits = x.to_bits();
    let k = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let m = f64::from_bits((bits & !(0x7ff << 52)) | (1023 << 52));
    (m, k + shift)
}

/// `m * 2^k` for `|m|` in [1, 2), rounded once.
fn scale(m: f64, k: i64) -> f64 {
    let pow2 = |k: i64| f64::from_bits(((k + 1023) as u64) << 52);
    if k > 1023 {
        m * f64::INFINITY
    } else if k >= -1022 {
        m * pow2(k)
    } else if k >= -2044 {
        // Exact to the least normal, then one rounding into the subnormals.
        m * pow2(-1022) * pow2(k + 1022)
    } else {
        m * 0.0
    }
}

/// The integer nearest to `v`, halfway values rounded away from zero (LRM
/// 9.3.6 leaves the direction of halfway rounding to the implementation).
pub fn round(v: f64, base: (i64, i64)) -> Out<i64> {
    let r = v.round();
    // Every finite f64 of magnitude below 2^127 fits i128 exactly.
    if !r.is_finite() || r.abs() >= 1.7e38 {
        return Err(Fault::overflow("the conversion"));
    }
    fit(r as i128, base, "the conversion")
}

/// The real nearest to an integer value.
pub fn to_real(v: i64) -> Real {
    Real::new(v as f64)
}

/// The position number of a physical literal known only by its binary64
/// value: the value times the unit's position, rounded down (LRM
/// 5.2.4.1), taking the value as the shortest decimal that reads back as
/// `value`. The evaluator uses it only when the literal's text is not at
/// hand; `literal::physical` reads the text exactly.
pub fn physical_real(value: f64, unit: i64, base: (i64, i64)) -> Out<i64> {
    let what = "the physical literal";
    if value == 0.0 || unit == 0 {
        return Ok(0);
    }
    if !value.is_finite() {
        return Err(Fault::overflow(what));
    }
    // `{:e}` prints the shortest round-trip digits: d.ddddde[-]x.
    let text = format!("{:e}", value.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let exponent: i64 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let fraction = mantissa.split_once('.').map_or(0, |(_, f)| f.len() as i64);
    let Ok(d) = digits.parse::<i128>() else {
        return Err(Fault::overflow(what));
    };
    let scale = exponent - fraction;
    let sign = if value < 0.0 { -1 } else { 1 };
    // d < 10^17 and |unit| < 2^63, so the product fits i128.
    let n = sign * d * i128::from(unit);
    let v = if scale >= 0 {
        let mut v = n;
        for _ in 0..scale {
            v = v.checked_mul(10).ok_or(Fault::overflow(what))?;
        }
        v
    } else if -scale > 38 {
        if n < 0 { -1 } else { 0 }
    } else {
        n.div_euclid(10i128.pow((-scale) as u32))
    };
    fit(v, base, what)
}

/// Compare two scalars of one type.
pub fn compare(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Real(x), Value::Real(y)) => {
            x.get().partial_cmp(&y.get()).unwrap_or(Ordering::Equal)
        }
        _ => Ordering::Equal,
    }
}

/// Whether two values of one type are equal (LRM 9.2.3): scalars by value,
/// arrays by matching elements from the left, so bounds do not matter.
pub fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => {
            x.dims.iter().zip(&y.dims).all(|(p, q)| p.len() == q.len())
                && x.data.len() == y.data.len()
                && x.data.iter().zip(y.data.iter()).all(|(p, q)| equal(&p, &q))
        }
        // Records are equal when their matching elements are (LRM 9.2.3).
        (Value::Record(x), Value::Record(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| equal(p, q))
        }
        // Two access values are equal when both designate the same object
        // or both are null (LRM 9.2.3).
        (Value::Access(x), Value::Access(y)) => x == y,
        (Value::Access(_), _) | (_, Value::Access(_)) => false,
        _ => compare(a, b) == Ordering::Equal && a.int().is_some() == b.int().is_some(),
    }
}

/// The order of two values of a scalar or discrete array type (LRM 9.2.3):
/// a null array is less than a non-null one; otherwise the leftmost
/// elements decide, then the tails.
pub fn order(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => {
            for (p, q) in x.data.iter().zip(y.data.iter()) {
                match compare(&p, &q) {
                    Ordering::Equal => {}
                    o => return o,
                }
            }
            x.data.len().cmp(&y.data.len())
        }
        _ => compare(a, b),
    }
}

/// A binary logical operator (LRM 9.2.2) on BIT or BOOLEAN positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Logic {
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
}

pub fn logic(op: Logic, a: bool, b: bool) -> bool {
    match op {
        Logic::And => a && b,
        Logic::Or => a || b,
        Logic::Nand => !(a && b),
        Logic::Nor => !(a || b),
        Logic::Xor => a != b,
        Logic::Xnor => a == b,
    }
}

/// The result of a short-circuit operation decided by its left operand
/// alone (LRM 9.2.2): `and` and `nand` evaluate the right operand only if
/// the left is true, `or` and `nor` only if it is false.
pub fn short_circuit(op: Logic, left: bool) -> Option<bool> {
    match (op, left) {
        (Logic::And, false) => Some(false),
        (Logic::Nand, false) => Some(true),
        (Logic::Or, true) => Some(true),
        (Logic::Nor, true) => Some(false),
        _ => None,
    }
}

/// The logical reduction of the elements of an array (LRM 9.2.2).
pub fn reduce(op: Logic, items: impl Iterator<Item = bool>) -> bool {
    let (base, negate) = match op {
        Logic::And => (Logic::And, false),
        Logic::Or => (Logic::Or, false),
        Logic::Xor => (Logic::Xor, false),
        Logic::Nand => (Logic::And, true),
        Logic::Nor => (Logic::Or, true),
        Logic::Xnor => (Logic::Xor, true),
    };
    let unit = base == Logic::And;
    let v = items.fold(unit, |acc, x| logic(base, acc, x));
    v != negate
}

/// The STD_ULOGIC positions of 'U', 'X', '0', '1', 'Z', 'W', 'L', 'H' and
/// '-' are 0 to 8.
const U: u8 = 0;
const X: u8 = 1;
const ZERO: u8 = 2;
const ONE: u8 = 3;
/// The STD_ULOGIC position of '-'.
pub const DONT_CARE: i64 = 8;

/// LRM 9.2.3, the matching equality of STD_ULOGIC.
const MATCH_EQ: [[u8; 9]; 9] = [
    [U, U, U, U, U, U, U, U, ONE],
    [U, X, X, X, X, X, X, X, ONE],
    [U, X, ONE, ZERO, X, X, ONE, ZERO, ONE],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, ONE],
    [U, X, X, X, X, X, X, X, ONE],
    [U, X, X, X, X, X, X, X, ONE],
    [U, X, ONE, ZERO, X, X, ONE, ZERO, ONE],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, ONE],
    [ONE, ONE, ONE, ONE, ONE, ONE, ONE, ONE, ONE],
];

/// LRM 9.2.3, the matching `?<` of STD_ULOGIC.
const MATCH_LT: [[u8; 9]; 9] = [
    [U, U, U, U, U, U, U, U, X],
    [U, X, X, X, X, X, X, X, X],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [U, X, ZERO, ZERO, X, X, ZERO, ZERO, X],
    [U, X, X, X, X, X, X, X, X],
    [U, X, X, X, X, X, X, X, X],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [U, X, ZERO, ZERO, X, X, ZERO, ZERO, X],
    [X, X, X, X, X, X, X, X, X],
];

/// The `not`, `and` and `or` of IEEE.STD_LOGIC_1164, which LRM 9.2.3
/// composes the other matching operators from.
const NOT: [u8; 9] = [U, X, ONE, ZERO, X, X, ONE, ZERO, X];
const AND: [[u8; 9]; 9] = [
    [U, U, ZERO, U, U, U, ZERO, U, U],
    [U, X, ZERO, X, X, X, ZERO, X, X],
    [ZERO; 9],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [U, X, ZERO, X, X, X, ZERO, X, X],
    [U, X, ZERO, X, X, X, ZERO, X, X],
    [ZERO; 9],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [U, X, ZERO, X, X, X, ZERO, X, X],
];
const OR: [[u8; 9]; 9] = [
    [U, U, U, ONE, U, U, U, ONE, U],
    [U, X, X, ONE, X, X, X, ONE, X],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [ONE; 9],
    [U, X, X, ONE, X, X, X, ONE, X],
    [U, X, X, ONE, X, X, X, ONE, X],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [ONE; 9],
    [U, X, X, ONE, X, X, X, ONE, X],
];

/// A matching relational operator (LRM 9.2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Matching {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// A matching operator on two BIT positions: '1' when the ordinary
/// relation holds.
pub fn match_bit(op: Matching, a: i64, b: i64) -> i64 {
    let r = match op {
        Matching::Eq => a == b,
        Matching::Ne => a != b,
        Matching::Lt => a < b,
        Matching::Le => a <= b,
        Matching::Gt => a > b,
        Matching::Ge => a >= b,
    };
    i64::from(r)
}

/// A matching operator on two STD_ULOGIC positions.
pub fn match_ulogic(op: Matching, a: i64, b: i64) -> i64 {
    let (a, b) = (a.clamp(0, 8) as usize, b.clamp(0, 8) as usize);
    let eq = MATCH_EQ[a][b];
    let lt = MATCH_LT[a][b];
    let r = match op {
        Matching::Eq => eq,
        Matching::Ne => NOT[eq as usize],
        Matching::Lt => lt,
        Matching::Le => OR[lt as usize][eq as usize],
        Matching::Gt => NOT[OR[lt as usize][eq as usize] as usize],
        Matching::Ge => NOT[lt as usize],
    };
    i64::from(r)
}

/// The unary `and` of STD_ULOGIC positions, for matching equality of
/// arrays.
pub fn and_ulogic(items: impl Iterator<Item = i64>) -> i64 {
    i64::from(items.fold(ONE, |acc, x| AND[acc as usize][x.clamp(0, 8) as usize]))
}

pub fn not_ulogic(a: i64) -> i64 {
    i64::from(NOT[a.clamp(0, 8) as usize])
}

/// A shift or rotate operator (LRM 9.2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shift {
    Sll,
    Srl,
    Sla,
    Sra,
    Rol,
    Ror,
}

/// Shift the elements of a one-dimensional array by `r` positions; the
/// result has the index range of `l`. `fill` is T'LEFT of the element type.
pub fn shift(op: Shift, l: &ArrayVal, r: i64, fill: Value) -> ArrayVal {
    let n = l.data.len();
    if r == 0 || n == 0 {
        return l.clone();
    }
    let (op, r) = if r < 0 {
        let flipped = match op {
            Shift::Sll => Shift::Srl,
            Shift::Srl => Shift::Sll,
            Shift::Sla => Shift::Sra,
            Shift::Sra => Shift::Sla,
            Shift::Rol => Shift::Ror,
            Shift::Ror => Shift::Rol,
        };
        (flipped, r.unsigned_abs())
    } else {
        (op, r as u64)
    };
    let items: Vec<Value> = l.data.iter().collect();
    let at = |i: i128| -> Value { items[i as usize].clone() };
    let n128 = n as i128;
    let k = i128::from(r.min(u64::MAX >> 1) as i64);
    let out: Vec<Value> = (0..n128)
        .map(|i| match op {
            // Element i of the result is element i + k of the operand
            // for a left shift, i - k for a right shift.
            Shift::Sll => {
                if i + k < n128 {
                    at(i + k)
                } else {
                    fill.clone()
                }
            }
            Shift::Srl => {
                if i - k >= 0 {
                    at(i - k)
                } else {
                    fill.clone()
                }
            }
            Shift::Sla => at((i + k).min(n128 - 1)),
            Shift::Sra => at((i - k).max(0)),
            Shift::Rol => at((i + k).rem_euclid(n128)),
            Shift::Ror => at((i - k).rem_euclid(n128)),
        })
        .collect();
    ArrayVal {
        dims: l.dims.clone(),
        data: ArrayData::pack(l.data.packing(), out),
    }
}

/// The index range of a concatenation or of an array that a literal or an
/// implicit array denotes: `len` values from S'LEFT in the direction of S,
/// the index subtype of the result's base type (LRM 9.2.5, 9.3.2). A null
/// range runs from S'LEFT to the value on its left, or when S'LEFT has no
/// value on its left in the base range, from the value on its right to
/// S'LEFT.
pub fn positional(s_left: i64, dir: Dir, len: usize, base: (i64, i64)) -> Out<Bounds> {
    let step: i128 = match dir {
        Dir::To => 1,
        Dir::Downto => -1,
    };
    let what = "the index range";
    if len == 0 {
        let before = i128::from(s_left) - step;
        if before >= i128::from(base.0) && before <= i128::from(base.1) {
            return Ok(Bounds::new(s_left, dir, before as i64));
        }
        let after = fit(i128::from(s_left) + step, base, what)?;
        return Ok(Bounds::new(after, dir, s_left));
    }
    let right = i128::from(s_left) + step * (len as i128 - 1);
    Ok(Bounds::new(s_left, dir, fit(right, base, what)?))
}

/// Concatenate the elements of two one-dimensional arrays into an array
/// with index range `bounds` (LRM 9.2.5).
pub fn concat(l: &ArrayVal, r: &ArrayVal, bounds: Bounds, packing: Packing) -> ArrayVal {
    let items = l.data.iter().chain(r.data.iter());
    ArrayVal::one(bounds, ArrayData::pack(packing, items))
}

/// [`concat`] of a left operand that is no longer needed: its elements are
/// kept in place and those of `r` appended, so a chain of concatenations
/// copies each element once. Returns the number of elements copied.
pub fn concat_owned(
    l: ArrayVal,
    r: &ArrayVal,
    bounds: Bounds,
    packing: Packing,
) -> (ArrayVal, usize) {
    let mut data = l.data;
    if data.packing() == packing && data.append(&r.data) {
        return (ArrayVal::one(bounds, data), r.len());
    }
    let l = ArrayVal { dims: l.dims, data };
    let n = l.len() + r.len();
    (concat(&l, r, bounds, packing), n)
}

/// The value as a one-element array, for concatenation with an element.
pub fn single(v: Value, bounds: Bounds, packing: Packing) -> ArrayVal {
    ArrayVal::one(bounds, ArrayData::pack(packing, [v]))
}

pub fn array(v: ArrayVal) -> Value {
    Value::Array(Arc::new(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_powers_neither_overflow_nor_underflow_in_between() {
        let p = |a, e| real_pow(a, e).map(Real::get);
        assert_eq!(p(2.0, -1074), Ok(f64::from_bits(1)));
        assert_eq!(p(0.5, 1074), Ok(f64::from_bits(1)));
        assert_eq!(p(2.0, -1075), Ok(0.0));
        assert_eq!(p(2.0, 1023), Ok(2f64.powi(1023)));
        assert!(p(2.0, 1024).is_err());
        assert_eq!(p(-2.0, 3), Ok(-8.0));
        assert_eq!(p(2.0, -2), Ok(0.25));
        assert_eq!(p(1.5, 0), Ok(1.0));
        assert_eq!(p(0.0, 0), Ok(1.0));
        assert!(p(0.0, -1).is_err());
        assert_eq!(p(10.0, 2), Ok(100.0));
        assert_eq!(p(f64::from_bits(1), 1), Ok(f64::from_bits(1)));
    }

    #[test]
    fn mod_and_rem_signs_follow_the_lrm_examples() {
        // LRM 9.2.7 examples.
        let cases = [
            (5, 3, 2, 2),
            (-5, 3, -2, 1),
            (-5, -3, -2, -2),
            (5, -3, 2, -1),
        ];
        for (a, b, rem, md) in cases {
            assert_eq!(int(Arith::Rem, a, b, I32), Ok(rem), "{a} rem {b}");
            assert_eq!(int(Arith::Mod, a, b, I32), Ok(md), "{a} mod {b}");
        }
        assert_eq!(int(Arith::Div, -7, 2, I32), Ok(-3));
        assert_eq!(int(Arith::Div, 7, -2, I32), Ok(-3));
        assert_eq!(int(Arith::Mod, 1, 0, I32).unwrap_err().code, code::DIVISION);
    }

    #[test]
    fn integer_overflow_is_checked_against_the_base_range() {
        assert!(int(Arith::Add, i32::MAX as i64, 1, I32).is_err());
        assert_eq!(int(Arith::Add, i32::MAX as i64, 1, I64), Ok(1 << 31));
        assert!(int(Arith::Div, i64::MIN, -1, I64).is_err());
        assert!(int(Arith::Mul, i64::MAX, 2, I64).is_err());
        assert!(int_neg(i32::MIN as i64, I32).is_err());
        assert!(int_abs(i64::MIN, I64).is_err());
    }

    #[test]
    fn integer_exponentiation() {
        assert_eq!(int(Arith::Pow, 2, 30, I32), Ok(1 << 30));
        assert!(int(Arith::Pow, 2, 31, I32).is_err());
        assert_eq!(int(Arith::Pow, -2, 31, I32), Ok(i32::MIN as i64));
        assert_eq!(int(Arith::Pow, 0, 0, I32), Ok(1));
        assert_eq!(int(Arith::Pow, -1, i64::MAX, I64), Ok(-1));
        assert_eq!(int(Arith::Pow, 1, i64::MAX, I64), Ok(1));
        assert!(int(Arith::Pow, 3, 1 << 40, I64).is_err());
        assert_eq!(
            int(Arith::Pow, 2, -1, I32).unwrap_err().code,
            code::EXPONENT
        );
    }

    #[test]
    fn physical_literals_are_exact() {
        assert_eq!(physical_real(1.5, 1_000_000, I64), Ok(1_500_000));
        assert_eq!(physical_real(0.3, 1_000_000, I64), Ok(300_000));
        assert_eq!(physical_real(0.1, 3, I64), Ok(0));
        assert_eq!(physical_real(-0.5, 3, I64), Ok(-2));
        assert_eq!(physical_real(2.5e-7, 1_000_000_000, I64), Ok(250));
        assert!(physical_real(1e30, 1, I64).is_err());
    }

    #[test]
    fn rounding_is_half_away_from_zero() {
        assert_eq!(round(2.5, I32), Ok(3));
        assert_eq!(round(-2.5, I32), Ok(-3));
        assert_eq!(round(2.4999, I32), Ok(2));
        assert!(round(3e9, I32).is_err());
    }

    #[test]
    fn matching_operators_of_std_ulogic() {
        let (u, x, z, o, dash, h) = (0, 1, 2, 3, 8, 7);
        assert_eq!(match_ulogic(Matching::Eq, h, o), 3);
        assert_eq!(match_ulogic(Matching::Eq, z, o), 2);
        assert_eq!(match_ulogic(Matching::Eq, dash, u), 3);
        assert_eq!(match_ulogic(Matching::Ne, h, o), 2);
        assert_eq!(match_ulogic(Matching::Lt, z, o), 3);
        assert_eq!(match_ulogic(Matching::Ge, z, o), 2);
        assert_eq!(match_ulogic(Matching::Lt, x, o), 1);
    }

    #[test]
    fn shifts_and_rotates() {
        let v = ArrayVal::one(
            Bounds::new(3, Dir::Downto, 0),
            ArrayData::Bytes(vec![1, 0, 1, 1]),
        );
        let bytes = |a: ArrayVal| match a.data {
            ArrayData::Bytes(b) => b,
            _ => vec![],
        };
        assert_eq!(bytes(shift(Shift::Sll, &v, 1, Value::Int(0))), [0, 1, 1, 0]);
        assert_eq!(bytes(shift(Shift::Srl, &v, 1, Value::Int(0))), [0, 1, 0, 1]);
        assert_eq!(bytes(shift(Shift::Sra, &v, 2, Value::Int(0))), [1, 1, 1, 0]);
        assert_eq!(bytes(shift(Shift::Sla, &v, 1, Value::Int(0))), [0, 1, 1, 1]);
        assert_eq!(bytes(shift(Shift::Rol, &v, 1, Value::Int(0))), [0, 1, 1, 1]);
        assert_eq!(
            bytes(shift(Shift::Ror, &v, -1, Value::Int(0))),
            [0, 1, 1, 1]
        );
        assert_eq!(
            bytes(shift(Shift::Sll, &v, -1, Value::Int(0))),
            [0, 1, 0, 1]
        );
    }

    #[test]
    fn null_positional_ranges() {
        assert_eq!(
            positional(1, Dir::To, 0, I32),
            Ok(Bounds::new(1, Dir::To, 0))
        );
        assert_eq!(
            positional(i32::MIN as i64, Dir::To, 0, I32),
            Ok(Bounds::new(i32::MIN as i64 + 1, Dir::To, i32::MIN as i64))
        );
        assert_eq!(
            positional(0, Dir::To, 3, I32),
            Ok(Bounds::new(0, Dir::To, 2))
        );
        assert_eq!(
            positional(7, Dir::Downto, 8, I32),
            Ok(Bounds::new(7, Dir::Downto, 0))
        );
    }
}
