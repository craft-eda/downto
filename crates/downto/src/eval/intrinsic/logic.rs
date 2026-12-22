//! The intrinsics of STD_LOGIC_1164 (LRM 16.7). The package body is the
//! formal semantics of the package (16.7 b): every function here computes
//! what its body computes, with the result bounds the body gives, and
//! leaves to the body every call on which the body reports an assertion of
//! severity ERROR or FAILURE.
//!
//! Elements are position numbers of STD_ULOGIC: 'U' 0, 'X' 1, '0' 2,
//! '1' 3, 'Z' 4, 'W' 5, 'L' 6, 'H' 7, '-' 8; and of BIT: '0' 0, '1' 1.
use super::table::{Arg, Form, Logic, Shift, Strip};
use super::{Vector, boolean, vector};
use crate::eval::value::{Bounds, Dir, Value};

pub(super) const U: u8 = 0;
pub(super) const X: u8 = 1;
pub(super) const ZERO: u8 = 2;
pub(super) const ONE: u8 = 3;
const Z: u8 = 4;
const W: u8 = 5;
const L: u8 = 6;
const H: u8 = 7;

/// `and_table` of the package body, by left then right operand.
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

/// `or_table`.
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

/// `xor_table`.
const XOR: [[u8; 9]; 9] = [
    [U; 9],
    [U, X, X, X, X, X, X, X, X],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [U, X, ONE, ZERO, X, X, ONE, ZERO, X],
    [U, X, X, X, X, X, X, X, X],
    [U, X, X, X, X, X, X, X, X],
    [U, X, ZERO, ONE, X, X, ZERO, ONE, X],
    [U, X, ONE, ZERO, X, X, ONE, ZERO, X],
    [U, X, X, X, X, X, X, X, X],
];

/// `not_table`.
const NOT: [u8; 9] = [U, X, ONE, ZERO, X, X, ONE, ZERO, X];

/// `cvt_to_x01`, `cvt_to_x01z` and `cvt_to_ux01`.
const TO_X01: [u8; 9] = [X, X, ZERO, ONE, X, X, ZERO, ONE, X];
const TO_X01Z: [u8; 9] = [X, X, ZERO, ONE, Z, X, ZERO, ONE, X];
const TO_UX01: [u8; 9] = [U, X, ZERO, ONE, X, X, ZERO, ONE, X];

/// One element of a binary logical operation: the table, and `not_table`
/// of it for the negated operators.
pub(super) fn table(op: Logic, l: u8, r: u8) -> Option<u8> {
    let (l, r) = (usize::from(l), usize::from(r));
    let t = match op {
        Logic::And | Logic::Nand => AND.get(l)?.get(r)?,
        Logic::Or | Logic::Nor => OR.get(l)?.get(r)?,
        Logic::Xor | Logic::Xnor => XOR.get(l)?.get(r)?,
    };
    Some(match op {
        Logic::Nand | Logic::Nor | Logic::Xnor => NOT[usize::from(*t)],
        _ => *t,
    })
}

pub(super) fn not(v: u8) -> Option<u8> {
    NOT.get(usize::from(v)).copied()
}

fn scalar(v: &Value) -> Option<u8> {
    u8::try_from(v.int()?).ok().filter(|&b| b <= 8)
}

/// `(1 to n)`, the bounds the body's `result` variables take.
fn one_to(n: usize) -> Option<Bounds> {
    Some(Bounds::new(1, Dir::To, i64::try_from(n).ok()?))
}

/// `(n - 1 downto 0)`.
pub(super) fn down_to_zero(n: usize) -> Option<Bounds> {
    Some(Bounds::new(i64::try_from(n).ok()? - 1, Dir::Downto, 0))
}

/// A binary logical operator. Vectors of different lengths fail an
/// assertion of severity FAILURE in the body: the body answers.
pub(super) fn binary(op: Logic, form: Form, args: &[Value]) -> Option<Value> {
    let [a, b] = args else { return None };
    match form {
        Form::Ss => Some(Value::Int(i64::from(table(op, scalar(a)?, scalar(b)?)?))),
        Form::Vv => {
            let (l, r) = (Vector::of(a)?, Vector::of(b)?);
            if l.data.len() != r.data.len() {
                return None;
            }
            let out = l
                .data
                .iter()
                .zip(r.data)
                .map(|(x, y)| table(op, *x, *y))
                .collect::<Option<Vec<u8>>>()?;
            Some(vector(one_to(out.len())?, out))
        }
        Form::Vs => {
            let (l, r) = (Vector::of(a)?, scalar(b)?);
            let out = l
                .data
                .iter()
                .map(|x| table(op, *x, r))
                .collect::<Option<Vec<u8>>>()?;
            Some(vector(one_to(out.len())?, out))
        }
        Form::Sv => {
            let (l, r) = (scalar(a)?, Vector::of(b)?);
            let out = r
                .data
                .iter()
                .map(|y| table(op, l, *y))
                .collect::<Option<Vec<u8>>>()?;
            Some(vector(one_to(out.len())?, out))
        }
    }
}

/// `not` of a STD_ULOGIC or, into `(1 to n)`, of a vector.
pub(super) fn negate(vector_arg: bool, args: &[Value]) -> Option<Value> {
    let [a] = args else { return None };
    if !vector_arg {
        return Some(Value::Int(i64::from(not(scalar(a)?)?)));
    }
    let v = Vector::of(a)?;
    let out = v
        .data
        .iter()
        .map(|x| not(*x))
        .collect::<Option<Vec<u8>>>()?;
    Some(vector(one_to(out.len())?, out))
}

/// A reduction: the body folds the table over the elements from the right,
/// starting from '1' for `and` and `nand` and '0' otherwise, and negates
/// the result for the negated operators.
pub(super) fn reduce(op: Logic, args: &[Value]) -> Option<Value> {
    let [a] = args else { return None };
    let v = Vector::of(a)?;
    let (base, start) = match op {
        Logic::And | Logic::Nand => (Logic::And, ONE),
        Logic::Or | Logic::Nor => (Logic::Or, ZERO),
        Logic::Xor | Logic::Xnor => (Logic::Xor, ZERO),
    };
    let mut acc = start;
    for x in v.data.iter().rev() {
        acc = table(base, *x, acc)?;
    }
    if matches!(op, Logic::Nand | Logic::Nor | Logic::Xnor) {
        acc = not(acc)?;
    }
    Some(Value::Int(i64::from(acc)))
}

/// `sll`, `srl`, `rol` and `ror` of STD_ULOGIC_VECTOR, into `(1 to n)`. A
/// negative count is the opposite shift by its negation; the body negates
/// it, which fails for INTEGER'LOW, and a rotation of a null vector
/// divides by zero: the body answers both.
pub(super) fn shift(s: Shift, args: &[Value]) -> Option<Value> {
    let [a, c] = args else { return None };
    let v = Vector::of(a)?;
    let r = c.int()?;
    let n = v.data.len();
    if r == i64::from(i32::MIN) || (n == 0 && matches!(s, Shift::Rol | Shift::Ror)) {
        return None;
    }
    // The body computes `r + 1` and `l'length - r` and their mirror
    // images in INTEGER; counts this large overflow there.
    if r.unsigned_abs() >= i32::MAX as u64 - n as u64 {
        return None;
    }
    let (s, r) = match (s, r < 0) {
        (s, false) => (s, r as u64),
        (Shift::Sll, true) => (Shift::Srl, r.unsigned_abs()),
        (Shift::Srl, true) => (Shift::Sll, r.unsigned_abs()),
        (Shift::Rol, true) => (Shift::Ror, r.unsigned_abs()),
        (Shift::Ror, true) => (Shift::Rol, r.unsigned_abs()),
        _ => return None,
    };
    let out = match s {
        Shift::Sll | Shift::Srl => {
            let k = usize::try_from(r).ok()?.min(n);
            let mut out = vec![ZERO; n];
            if s == Shift::Sll {
                out[..n - k].copy_from_slice(&v.data[k..]);
            } else {
                out[k..].copy_from_slice(&v.data[..n - k]);
            }
            out
        }
        Shift::Rol | Shift::Ror => {
            let k = usize::try_from(r % n as u64).ok()?;
            let mut out = v.data.to_vec();
            if s == Shift::Rol {
                out.rotate_left(k);
            } else {
                out.rotate_right(k);
            }
            out
        }
        _ => return None,
    };
    Some(vector(one_to(n)?, out))
}

/// The conversions between BIT and STD_ULOGIC.
pub(super) fn to_bit(args: &[Value]) -> Option<Value> {
    let [s, xmap] = args else { return None };
    Some(Value::Int(bit_of(scalar(s)?, xmap.int()?)?))
}

fn bit_of(s: u8, xmap: i64) -> Option<i64> {
    Some(match s {
        ZERO | L => 0,
        ONE | H => 1,
        0..=8 => xmap,
        _ => return None,
    })
}

/// `To_bitvector`, into `(n - 1 downto 0)`.
pub(super) fn to_bitvector(args: &[Value]) -> Option<Value> {
    let [s, xmap] = args else { return None };
    let v = Vector::of(s)?;
    let x = xmap.int()?;
    let out = v
        .data
        .iter()
        .map(|e| bit_of(*e, x).and_then(|b| u8::try_from(b).ok()))
        .collect::<Option<Vec<u8>>>()?;
    Some(vector(down_to_zero(out.len())?, out))
}

fn from_bit(b: u8) -> Option<u8> {
    match b {
        0 => Some(ZERO),
        1 => Some(ONE),
        _ => None,
    }
}

pub(super) fn to_std_ulogic(args: &[Value]) -> Option<Value> {
    let [b] = args else { return None };
    Some(Value::Int(i64::from(from_bit(
        u8::try_from(b.int()?).ok()?,
    )?)))
}

/// To_StdLogicVector and To_StdULogicVector, into `(n - 1 downto 0)`.
pub(super) fn to_sulv(from: Arg, args: &[Value]) -> Option<Value> {
    let [a] = args else { return None };
    let v = Vector::of(a)?;
    let out = match from {
        Arg::Bits => v
            .data
            .iter()
            .map(|b| from_bit(*b))
            .collect::<Option<Vec<u8>>>()?,
        Arg::Sulv => v.data.to_vec(),
        _ => return None,
    };
    Some(vector(down_to_zero(out.len())?, out))
}

/// To_X01, To_X01Z and To_UX01: a vector argument gives `(1 to n)`.
pub(super) fn strip(s: Strip, a: Arg, args: &[Value]) -> Option<Value> {
    let [v] = args else { return None };
    let t = match s {
        Strip::X01 => &TO_X01,
        Strip::X01z => &TO_X01Z,
        Strip::Ux01 => &TO_UX01,
    };
    let one = |e: u8| -> Option<u8> {
        match a {
            Arg::Sul | Arg::Sulv => t.get(usize::from(e)).copied(),
            Arg::Bit | Arg::Bits => from_bit(e),
        }
    };
    match a {
        Arg::Sul | Arg::Bit => Some(Value::Int(i64::from(one(scalar(v)?)?))),
        Arg::Sulv | Arg::Bits => {
            let x = Vector::of(v)?;
            let out = x
                .data
                .iter()
                .map(|e| one(*e))
                .collect::<Option<Vec<u8>>>()?;
            Some(vector(one_to(out.len())?, out))
        }
    }
}

/// TO_01: '0' and 'L' give '0', '1' and 'H' give '1'. A vector with any
/// other element becomes XMAP throughout; a vector result is
/// `(n - 1 downto 0)`.
pub(super) fn to_01(a: Arg, args: &[Value]) -> Option<Value> {
    let [v, xmap] = args else { return None };
    let xmap = scalar(xmap)?;
    match a {
        Arg::Sul => Some(Value::Int(i64::from(strict_01(scalar(v)?).unwrap_or(xmap)))),
        Arg::Bit => Some(Value::Int(i64::from(from_bit(scalar(v)?)?))),
        Arg::Sulv => {
            let x = Vector::of(v)?;
            let n = x.data.len();
            let out = x
                .data
                .iter()
                .map(|e| strict_01(*e))
                .collect::<Option<Vec<u8>>>()
                .unwrap_or_else(|| vec![xmap; n]);
            Some(vector(down_to_zero(n)?, out))
        }
        Arg::Bits => {
            let x = Vector::of(v)?;
            let out = x
                .data
                .iter()
                .map(|b| from_bit(*b))
                .collect::<Option<Vec<u8>>>()?;
            Some(vector(down_to_zero(out.len())?, out))
        }
    }
}

/// '0' or '1' for an element that has a logic level, else nothing.
pub(super) fn strict_01(e: u8) -> Option<u8> {
    match e {
        ZERO | L => Some(ZERO),
        ONE | H => Some(ONE),
        _ => None,
    }
}

/// `??`: '1' or 'H'.
pub(super) fn cond(args: &[Value]) -> Option<Value> {
    let [v] = args else { return None };
    Some(boolean(matches!(scalar(v)?, ONE | H)))
}

/// Is_X: 'U', 'X', 'Z', 'W' or '-' anywhere.
pub(super) fn is_x(vector_arg: bool, args: &[Value]) -> Option<Value> {
    let [v] = args else { return None };
    let unknown = |e: u8| matches!(e, U | X | Z | W | 8);
    if vector_arg {
        let x = Vector::of(v)?;
        Some(boolean(x.data.iter().any(|e| unknown(*e))))
    } else {
        Some(boolean(unknown(scalar(v)?)))
    }
}
