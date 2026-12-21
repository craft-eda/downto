//! The intrinsics of NUMERIC_STD, NUMERIC_BIT, NUMERIC_STD_UNSIGNED and
//! NUMERIC_BIT_UNSIGNED (LRM 16.8.5). Each computes what the package body
//! computes, with the bounds the body gives its result: `(N - 1 downto
//! 0)`, the null `(0 downto 1)` of NAU and NAS, and, where the body returns
//! its argument itself, the argument's bounds. The bodies of the unsigned
//! packages convert to UNSIGNED and back, which keeps bounds, so they share
//! the UNSIGNED rows.
//!
//! An element of STD_ULOGIC is read through TO_01 with 'X' as the map, as
//! the bodies read operands of arithmetic and relational operators: 'L'
//! and 'H' count as '0' and '1', and any other metavalue makes the operand
//! unknown. Every call on which the body fails, such as a conversion out of
//! the range of INTEGER or an index into a null vector, is left to the
//! body. The assertions of severity WARNING that the bodies report on null
//! and unknown operands are not diagnostics of static evaluation.
use super::logic::{self, down_to_zero};
use super::table::{Cmp, Elem, NumOp, Operands, Shift};
use super::{Vector, boolean, vector};
use crate::eval::interp::ELEMENTS;
use crate::eval::value::{Bounds, Dir, Value};
use std::cmp::Ordering;

/// The vector type of an operation: its element type and whether it is
/// SIGNED.
#[derive(Clone, Copy)]
struct Num {
    elem: Elem,
    signed: bool,
}

/// An operand read through TO_01.
enum Read {
    /// The bits, leftmost first: the leftmost is the most significant.
    Bits(Vec<bool>),
    /// An element that is not '0', '1', 'L' or 'H'.
    Unknown,
}

impl Num {
    fn zero(self) -> u8 {
        match self.elem {
            Elem::Std => logic::ZERO,
            Elem::Bit => 0,
        }
    }

    fn encode(self, b: bool) -> u8 {
        match (self.elem, b) {
            (Elem::Std, false) => logic::ZERO,
            (Elem::Std, true) => logic::ONE,
            (Elem::Bit, b) => u8::from(b),
        }
    }

    /// The elements of a result.
    fn encode_all(self, bits: &[bool]) -> Vec<u8> {
        bits.iter().map(|b| self.encode(*b)).collect()
    }

    /// TO_01 of the elements; nothing for an element that is not one of
    /// the type's.
    fn read(self, raw: &[u8]) -> Option<Read> {
        let mut bits = Vec::with_capacity(raw.len());
        let mut unknown = false;
        for e in raw {
            match self.elem {
                Elem::Std => match logic::strict_01(*e) {
                    Some(b) => bits.push(b == logic::ONE),
                    None if *e <= 8 => unknown = true,
                    None => return None,
                },
                Elem::Bit => match e {
                    0 | 1 => bits.push(*e == 1),
                    _ => return None,
                },
            }
        }
        Some(if unknown {
            Read::Unknown
        } else {
            Read::Bits(bits)
        })
    }

    /// NAU or NAS.
    fn null(self) -> Option<Value> {
        Some(vector(Bounds::new(0, Dir::Downto, 1), Vec::new()))
    }

    /// A result of `n` elements, `(n - 1 downto 0)`.
    fn out(self, data: Vec<u8>) -> Option<Value> {
        Some(vector(down_to_zero(data.len())?, data))
    }

    /// The result of an operation on an unknown operand: 'X' throughout.
    fn unknown(self, n: usize) -> Option<Value> {
        match self.elem {
            Elem::Std => self.out(vec![logic::X; n]),
            Elem::Bit => None,
        }
    }

    /// The low `n` bits of `v` in two's complement, as TO_UNSIGNED and
    /// TO_SIGNED compute them, leftmost first.
    fn of_int(self, v: i64, n: usize) -> Vec<u8> {
        (0..n)
            .rev()
            .map(|i| self.encode(if i >= 64 { v < 0 } else { (v >> i) & 1 == 1 }))
            .collect()
    }
}

/// A size given as an integer, within what one call may create.
fn size(v: &Value) -> Option<i64> {
    let n = v.int()?;
    (n <= ELEMENTS as i64).then_some(n)
}

pub(super) fn eval(elem: Elem, signed: bool, op: NumOp, args: &[Value]) -> Option<Value> {
    let t = Num { elem, signed };
    match op {
        NumOp::ToInteger => to_integer(t, args),
        NumOp::ToVector { size_res } => {
            let [a, s] = args else { return None };
            let n = if size_res {
                Vector::of(s)?.data.len() as i64
            } else {
                size(s)?
            };
            if n < 1 {
                return t.null();
            }
            t.out(t.of_int(a.int()?, usize::try_from(n).ok()?))
        }
        NumOp::Resize { size_res } => {
            let [a, s] = args else { return None };
            let n = if size_res {
                Vector::of(s)?.data.len() as i64
            } else {
                size(s)?
            };
            resize(t, Vector::of(a)?.data, n)
        }
        NumOp::Add(o) => arith(t, o, args, false),
        NumOp::Sub(o) => arith(t, o, args, true),
        NumOp::Mul(o) => {
            let (l, r) = operands(t, o, args)?;
            mul(t, &l, &r)
        }
        NumOp::Abs | NumOp::Neg => {
            let [a] = args else { return None };
            let raw = Vector::of(a)?.data;
            if raw.is_empty() {
                return t.null();
            }
            let Read::Bits(bits) = t.read(raw)? else {
                return t.unknown(raw.len());
            };
            let negative = bits[0];
            let bits = if op == NumOp::Neg || negative {
                negate(&bits)
            } else {
                bits
            };
            t.out(t.encode_all(&bits))
        }
        NumOp::Cmp(c, o) => compare(t, c, o, args),
        NumOp::ShiftFn(s) => {
            let [a, c] = args else { return None };
            let v = Vector::of(a)?;
            let c = u64::try_from(c.int()?).ok()?;
            shift(t, v, s, c, t.signed)
        }
        NumOp::ShiftOp(s) => {
            let [a, c] = args else { return None };
            let v = Vector::of(a)?;
            let c = c.int()?;
            // The bodies negate a negative count, which fails for
            // INTEGER'LOW.
            if c <= i64::from(i32::MIN) {
                return None;
            }
            let (s, arith_right) = match (s, c >= 0) {
                (Shift::Sll, true) => (Shift::Sll, false),
                (Shift::Sll, false) => (Shift::Srl, false),
                (Shift::Srl, true) => (Shift::Srl, false),
                (Shift::Srl, false) => (Shift::Sll, false),
                (Shift::Rol, true) | (Shift::Ror, false) => (Shift::Rol, false),
                (Shift::Ror, true) | (Shift::Rol, false) => (Shift::Ror, false),
                (Shift::Sla, true) | (Shift::Sra, false) => (Shift::Sll, false),
                (Shift::Sla, false) | (Shift::Sra, true) => (Shift::Srl, t.signed),
            };
            shift(t, v, s, c.unsigned_abs(), arith_right)
        }
    }
}

/// TO_INTEGER: 0 for a null or unknown operand. A value outside the range
/// of the result type fails in the body.
fn to_integer(t: Num, args: &[Value]) -> Option<Value> {
    let [a] = args else { return None };
    let raw = Vector::of(a)?.data;
    if raw.is_empty() {
        return Some(Value::Int(0));
    }
    let Read::Bits(bits) = t.read(raw)? else {
        return Some(Value::Int(0));
    };
    let v = value(&bits, t.signed)?;
    let low = if t.signed { i64::from(i32::MIN) } else { 0 };
    (low..=i64::from(i32::MAX))
        .contains(&v)
        .then_some(Value::Int(v))
}

/// The value of a vector that fits in 64 bits.
fn value(bits: &[bool], signed: bool) -> Option<i64> {
    let negative = signed && bits.first() == Some(&true);
    let mut v: i64 = if negative { -1 } else { 0 };
    for b in bits {
        v = v.checked_mul(2)?.checked_add(i64::from(*b))?;
    }
    Some(v)
}

/// RESIZE: a null argument gives zeros. UNSIGNED keeps the low elements,
/// with zeros on the left; SIGNED fills with the leftmost element and
/// keeps the low `min(length, new size) - 1` elements. Elements are copied,
/// metavalues included.
fn resize(t: Num, raw: &[u8], n: i64) -> Option<Value> {
    if n < 1 {
        return t.null();
    }
    let n = usize::try_from(n).ok()?;
    let len = raw.len();
    if len == 0 {
        return t.out(vec![t.zero(); n]);
    }
    let mut out = if t.signed {
        vec![raw[0]; n]
    } else {
        vec![t.zero(); n]
    };
    let keep = if t.signed { len.min(n) - 1 } else { len.min(n) };
    out[n - keep..].copy_from_slice(&raw[len - keep..]);
    t.out(out)
}

/// The two vector operands of an arithmetic operator, as the body forms
/// them: an integer through TO_UNSIGNED or TO_SIGNED with the length of the
/// vector, an element as the low element of a vector of zeros of that
/// length. Each is the raw elements, or the result a null vector gives.
#[allow(clippy::type_complexity)]
fn operands(
    t: Num,
    o: Operands,
    args: &[Value],
) -> Option<(Result<Vec<u8>, Value>, Result<Vec<u8>, Value>)> {
    let [a, b] = args else { return None };
    let from_int = |x: &Value, n: usize| -> Option<Result<Vec<u8>, Value>> {
        if n == 0 {
            return Some(Err(t.null()?));
        }
        Some(Ok(t.of_int(x.int()?, n)))
    };
    // A STD_ULOGIC or BIT operand: the body indexes a vector of the other
    // operand's length at 0, which fails for a null vector.
    let element = |x: &Value, n: usize| -> Option<Vec<u8>> {
        let e = u8::try_from(x.int()?).ok()?;
        if n == 0 {
            return None;
        }
        let mut v = vec![t.zero(); n];
        v[n - 1] = e;
        Some(v)
    };
    Some(match o {
        Operands::Vv => (
            Ok(Vector::of(a)?.data.to_vec()),
            Ok(Vector::of(b)?.data.to_vec()),
        ),
        Operands::Vi => {
            let l = Vector::of(a)?.data;
            (Ok(l.to_vec()), from_int(b, l.len())?)
        }
        Operands::Iv => {
            let r = Vector::of(b)?.data;
            (from_int(a, r.len())?, Ok(r.to_vec()))
        }
        Operands::Ve => {
            let l = Vector::of(a)?.data;
            (Ok(l.to_vec()), Ok(element(b, l.len())?))
        }
        Operands::Ev => {
            let r = Vector::of(b)?.data;
            (Ok(element(a, r.len())?), Ok(r.to_vec()))
        }
    })
}

/// "+" and "-": the operands extended to the longer length, an unknown
/// operand giving 'X' throughout, the sum taken modulo 2 ** length.
fn arith(t: Num, o: Operands, args: &[Value], subtract: bool) -> Option<Value> {
    let (l, r) = operands(t, o, args)?;
    let (l, r) = match (l, r) {
        (Err(v), _) | (_, Err(v)) => return Some(v),
        (Ok(l), Ok(r)) => (l, r),
    };
    if l.is_empty() || r.is_empty() {
        return t.null();
    }
    let n = l.len().max(r.len());
    let (Read::Bits(l), Read::Bits(r)) = (t.read(&l)?, t.read(&r)?) else {
        return t.unknown(n);
    };
    let (l, r) = (extend(&l, n, t.signed), extend(&r, n, t.signed));
    let sum = if subtract {
        let not_r: Vec<bool> = r.iter().map(|b| !b).collect();
        add(&l, &not_r, true)
    } else {
        add(&l, &r, false)
    };
    t.out(t.encode_all(&sum))
}

/// `bits` extended on the left to `n` bits with its sign or with zeros.
fn extend(bits: &[bool], n: usize, signed: bool) -> Vec<bool> {
    let fill = signed && bits.first() == Some(&true);
    let mut out = vec![fill; n - bits.len()];
    out.extend_from_slice(bits);
    out
}

/// The sum of two vectors of one length and a carry, modulo 2 ** length.
fn add(l: &[bool], r: &[bool], carry: bool) -> Vec<bool> {
    let mut c = carry;
    let mut out = vec![false; l.len()];
    for i in (0..l.len()).rev() {
        let (a, b) = (l[i], r[i]);
        out[i] = a ^ b ^ c;
        c = (a && b) || (a && c) || (b && c);
    }
    out
}

fn negate(bits: &[bool]) -> Vec<bool> {
    let not: Vec<bool> = bits.iter().map(|b| !b).collect();
    let one: Vec<bool> = (0..bits.len()).map(|i| i + 1 == bits.len()).collect();
    add(&not, &one, false)
}

/// "*": a result as long as both operands together, 'X' throughout for an
/// unknown operand. The product of the values fits that length exactly.
fn mul(t: Num, l: &Result<Vec<u8>, Value>, r: &Result<Vec<u8>, Value>) -> Option<Value> {
    let (l, r) = match (l, r) {
        (Err(v), _) | (_, Err(v)) => return Some(v.clone()),
        (Ok(l), Ok(r)) => (l, r),
    };
    if l.is_empty() || r.is_empty() {
        return t.null();
    }
    let n = l.len() + r.len();
    // The body adds one partial product per element of the left operand;
    // beyond this many element operations it stops at the limit on steps
    // first, so it answers.
    if (l.len() as u64).saturating_mul(n as u64) > 1 << 26 {
        return None;
    }
    let (Read::Bits(l), Read::Bits(r)) = (t.read(l)?, t.read(r)?) else {
        return t.unknown(n);
    };
    let (l, r) = (
        limbs(&extend(&l, n, t.signed)),
        limbs(&extend(&r, n, t.signed)),
    );
    let mut p = vec![0u64; l.len()];
    for (i, a) in l.iter().enumerate() {
        let mut carry = 0u128;
        for (j, b) in r.iter().enumerate().take(p.len() - i) {
            let s = u128::from(*a) * u128::from(*b) + u128::from(p[i + j]) + carry;
            p[i + j] = s as u64;
            carry = s >> 64;
        }
    }
    let bits: Vec<bool> = (0..n)
        .rev()
        .map(|k| (p[k / 64] >> (k % 64)) & 1 == 1)
        .collect();
    t.out(t.encode_all(&bits))
}

/// Little-endian 64-bit limbs of a vector given most significant bit first.
fn limbs(bits: &[bool]) -> Vec<u64> {
    let n = bits.len();
    let mut out = vec![0u64; n.div_ceil(64)];
    for (k, b) in bits.iter().rev().enumerate() {
        if *b {
            out[k / 64] |= 1 << (k % 64);
        }
    }
    out
}

/// The relational operators: FALSE, or TRUE for "/=", when an operand is
/// null or unknown; otherwise the order of the values.
fn compare(t: Num, c: Cmp, o: Operands, args: &[Value]) -> Option<Value> {
    let [a, b] = args else { return None };
    let fallback = Some(boolean(c == Cmp::Ne));
    let int_bits = |x: &Value| -> Option<Vec<bool>> {
        let v = x.int()?;
        Some(
            (0..65)
                .rev()
                .map(|i| if i >= 64 { v < 0 } else { (v >> i) & 1 == 1 })
                .collect(),
        )
    };
    let vec_bits = |x: &Value| -> Option<Option<Vec<bool>>> {
        let raw = Vector::of(x)?.data;
        if raw.is_empty() {
            return Some(None);
        }
        Some(match t.read(raw)? {
            Read::Bits(b) => Some(b),
            Read::Unknown => None,
        })
    };
    // Null operands are tested before unknown ones, and both give the same
    // answer.
    let (l, ls, r, rs) = match o {
        Operands::Vv => {
            let (Some(l), Some(r)) = (vec_bits(a)?, vec_bits(b)?) else {
                return fallback;
            };
            (l, t.signed, r, t.signed)
        }
        Operands::Vi => {
            let Some(l) = vec_bits(a)? else {
                return fallback;
            };
            (l, t.signed, int_bits(b)?, true)
        }
        Operands::Iv => {
            let Some(r) = vec_bits(b)? else {
                return fallback;
            };
            (int_bits(a)?, true, r, t.signed)
        }
        Operands::Ve | Operands::Ev => return None,
    };
    let ord = order(&l, ls, &r, rs);
    Some(boolean(match c {
        Cmp::Lt => ord == Ordering::Less,
        Cmp::Le => ord != Ordering::Greater,
        Cmp::Gt => ord == Ordering::Greater,
        Cmp::Ge => ord != Ordering::Less,
        Cmp::Eq => ord == Ordering::Equal,
        Cmp::Ne => ord != Ordering::Equal,
    }))
}

/// The order of the values of two vectors, each SIGNED or not.
fn order(l: &[bool], ls: bool, r: &[bool], rs: bool) -> Ordering {
    let n = l.len().max(r.len()) + 1;
    let (l, r) = (extend(l, n, ls), extend(r, n, rs));
    match (l[0], r[0]) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => l.cmp(&r),
    }
}

/// SHIFT_LEFT, SHIFT_RIGHT, ROTATE_LEFT and ROTATE_RIGHT on the raw
/// elements, `arith_right` for the arithmetic right shift of SIGNED. A null
/// argument gives NAU or NAS. The arithmetic right shift returns its
/// argument itself, bounds included, for a count of 0 or an argument of one
/// element.
fn shift(t: Num, v: Vector<'_>, s: Shift, count: u64, arith_right: bool) -> Option<Value> {
    let raw = v.data;
    let n = raw.len();
    if n == 0 {
        return t.null();
    }
    let k = usize::try_from(count.min(n as u64)).ok()?;
    let out = match s {
        Shift::Sll => {
            let mut out = vec![t.zero(); n];
            out[..n - k].copy_from_slice(&raw[k..]);
            out
        }
        Shift::Srl if arith_right => {
            if n <= 1 || count == 0 {
                return Some(vector(v.bounds, raw.to_vec()));
            }
            let k = k.min(n - 1);
            let mut out = vec![raw[0]; n];
            out[k..].copy_from_slice(&raw[..n - k]);
            out
        }
        Shift::Srl => {
            let mut out = vec![t.zero(); n];
            out[k..].copy_from_slice(&raw[..n - k]);
            out
        }
        Shift::Rol | Shift::Ror => {
            let m = usize::try_from(count % n as u64).ok()?;
            let mut out = raw.to_vec();
            if s == Shift::Rol {
                out.rotate_left(m);
            } else {
                out.rotate_right(m);
            }
            out
        }
        Shift::Sla | Shift::Sra => return None,
    };
    t.out(out)
}
