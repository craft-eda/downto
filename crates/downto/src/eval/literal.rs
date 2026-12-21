//! Abstract literals as written (LRM 15.5), evaluated exactly: the text of
//! a physical literal's abstract part and the text read by `'VALUE`. The
//! value of a decimal or based literal is its digits times a power of its
//! base, so a product with a unit position can be floored without rounding
//! through binary64, whatever the number of digits or the exponent.
use super::ops::{Fault, Out, fit};

/// A decimal or based literal: `digits` in `base`, the last `frac` of
/// them after the point, times `base` to the power `exp`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Abstract {
    digits: Vec<u32>,
    base: u32,
    frac: u64,
    /// Saturated at ±10^30, far beyond any exponent that leaves a non-zero
    /// literal representable.
    exp: i128,
    /// Written with a point: a real literal.
    pub real: bool,
}

/// `digit {[underline] digit}` in `base`, appended to `out`; the number of
/// digits, or None when `s` is not of that form.
fn integer(s: &str, base: u32, out: &mut Vec<u32>) -> Option<u64> {
    if s.is_empty() || s.starts_with('_') || s.ends_with('_') || s.contains("__") {
        return None;
    }
    let mut n = 0;
    for c in s.chars().filter(|c| *c != '_') {
        out.push(c.to_digit(16).filter(|d| *d < base)?);
        n += 1;
    }
    Some(n)
}

/// `E [+] integer` or `E - integer`, saturated.
fn exponent(s: &str) -> Option<i128> {
    let (neg, s) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let mut digits = Vec::new();
    integer(s, 10, &mut digits)?;
    let cap = 10i128.pow(30);
    let v = digits
        .iter()
        .fold(0i128, |v, d| (v * 10 + i128::from(*d)).min(cap));
    Some(if neg { -v } else { v })
}

impl Abstract {
    /// Parse a decimal or based literal, without a sign (LRM 15.5.2,
    /// 15.5.3). Letters may be in either case.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.to_ascii_lowercase();
        let mut digits = Vec::new();
        let (base, mantissa, exp) = match s.split_once('#') {
            Some((b, rest)) => {
                let mut bd = Vec::new();
                integer(b, 10, &mut bd)?;
                let base = bd
                    .iter()
                    .try_fold(0u32, |v, d| v.checked_mul(10)?.checked_add(*d))
                    .filter(|b| (2..=16).contains(b))?;
                let (m, tail) = rest.split_once('#')?;
                let exp = match tail {
                    "" => None,
                    t => Some(t.strip_prefix('e')?),
                };
                (base, m.to_owned(), exp.map(str::to_owned))
            }
            None => match s.split_once('e') {
                Some((m, e)) => (10, m.to_owned(), Some(e.to_owned())),
                None => (10, s.clone(), None),
            },
        };
        let (int, frac) = match mantissa.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (mantissa.as_str(), None),
        };
        integer(int, base, &mut digits)?;
        let frac_digits = match frac {
            Some(f) => integer(f, base, &mut digits)?,
            None => 0,
        };
        let exp = match exp {
            Some(e) => exponent(&e)?,
            None => 0,
        };
        let real = frac.is_some();
        // An integer literal has no negative exponent (LRM 15.5.2).
        if !real && exp < 0 {
            return None;
        }
        Some(Self {
            digits,
            base,
            frac: frac_digits,
            exp,
            real,
        })
    }

    /// The literal times `scale`, rounded down, and whether that product is
    /// not an integer; None when the integer
    /// exceeds 2^127.
    fn floor_times(&self, scale: u64) -> Option<(u128, bool)> {
        let mut x = Big::default();
        for d in &self.digits {
            x.mul_add(u64::from(self.base), u64::from(*d));
        }
        x.mul_add(scale, 0);
        if x.is_zero() {
            return Some((0, false));
        }
        let e = self.exp - i128::from(self.frac);
        let mut inexact = false;
        if e >= 0 {
            // Each step at least doubles a non-zero value, so the loop
            // ends within 128 steps once the value exceeds 2^127.
            for _ in 0..e {
                x.mul_add(u64::from(self.base), 0);
                if x.bits() > 127 {
                    return None;
                }
            }
        } else {
            // Each step at least halves the value, so the loop ends once
            // it reaches zero.
            for _ in 0..-e {
                if x.is_zero() {
                    break;
                }
                inexact |= x.div(self.base) != 0;
            }
        }
        Some((x.to_u128()?, inexact))
    }

    /// The magnitude of the literal, if it is an integer literal below
    /// 2^127.
    pub fn integer(&self) -> Option<i128> {
        if self.real {
            return None;
        }
        let (v, _) = self.floor_times(1)?;
        i128::try_from(v).ok()
    }
}

/// The value of an integer literal with an optional leading sign, as
/// `'VALUE` reads it; None when the text is no integer literal or its value
/// exceeds 64 bits.
pub fn integer_value(s: &str) -> Option<i64> {
    let (neg, s) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    // The sign applies before narrowing, so the least 64-bit value reads.
    let v = Abstract::parse(s)?.integer()?;
    i64::try_from(if neg { -v } else { v }).ok()
}

/// The position number of a physical literal: the number `s`, which may
/// carry a leading sign, times `unit`, the position of the literal's unit,
/// rounded down (LRM 5.2.4.1). None when `s` is no abstract literal.
pub fn physical(s: &str, unit: i64, base: (i64, i64)) -> Option<Out<i64>> {
    let what = "the physical literal";
    let (neg, t) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let a = Abstract::parse(t)?;
    let Some((v, inexact)) = a.floor_times(unit.unsigned_abs()) else {
        return Some(Err(Fault::overflow(what)));
    };
    let Ok(v) = i128::try_from(v) else {
        return Some(Err(Fault::overflow(what)));
    };
    // The floor of a negative product is minus the ceiling of its
    // magnitude.
    let v = if neg != (unit < 0) {
        -v - i128::from(inexact)
    } else {
        v
    };
    Some(fit(v, base, what))
}

/// A non-negative integer of 32-bit limbs, least significant first.
#[derive(Debug, Default)]
struct Big(Vec<u32>);

impl Big {
    fn is_zero(&self) -> bool {
        self.0.iter().all(|l| *l == 0)
    }

    fn bits(&self) -> u64 {
        match self.0.iter().rposition(|l| *l != 0) {
            Some(i) => i as u64 * 32 + u64::from(32 - self.0[i].leading_zeros()),
            None => 0,
        }
    }

    /// self = self * m + a.
    fn mul_add(&mut self, m: u64, a: u64) {
        let mut carry = u128::from(a);
        for l in &mut self.0 {
            let v = u128::from(*l) * u128::from(m) + carry;
            *l = v as u32;
            carry = v >> 32;
        }
        while carry != 0 {
            self.0.push(carry as u32);
            carry >>= 32;
        }
    }

    /// self = self / d, returning the remainder.
    fn div(&mut self, d: u32) -> u32 {
        let mut rem = 0u64;
        for l in self.0.iter_mut().rev() {
            let v = (rem << 32) | u64::from(*l);
            *l = (v / u64::from(d)) as u32;
            rem = v % u64::from(d);
        }
        rem as u32
    }

    fn to_u128(&self) -> Option<u128> {
        if self.bits() > 128 {
            return None;
        }
        Some(
            self.0
                .iter()
                .rev()
                .fold(0u128, |v, l| (v << 32) | u128::from(*l)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::ops::I64;

    #[test]
    fn integers_with_exponents_end_quickly() {
        assert_eq!(integer_value("0E99999999999999999"), Some(0));
        assert_eq!(
            integer_value("0e9999999999999999999999999999999999999999"),
            Some(0)
        );
        assert_eq!(integer_value("1E99999999999999999"), None);
        assert_eq!(integer_value("2#1010#e2"), Some(40));
        assert_eq!(integer_value("16#FF#"), Some(255));
        assert_eq!(integer_value("-1_000"), Some(-1000));
        assert_eq!(integer_value("1e-1"), None);
        assert_eq!(integer_value("1.0"), None);
        assert_eq!(integer_value("1__0"), None);
        assert_eq!(integer_value("17#1#"), None);
        assert_eq!(integer_value("-9223372036854775808"), Some(i64::MIN));
        assert_eq!(integer_value("-16#8000_0000_0000_0000#"), Some(i64::MIN));
        assert_eq!(integer_value("9223372036854775807"), Some(i64::MAX));
        assert_eq!(integer_value("9223372036854775808"), None);
        assert_eq!(integer_value("-9223372036854775809"), None);
    }

    #[test]
    fn physical_literals_are_floored_exactly() {
        assert_eq!(physical("0.15", 10, I64), Some(Ok(1)));
        assert_eq!(physical("0.25", 10, I64), Some(Ok(2)));
        assert_eq!(physical("0.5", 1, I64), Some(Ok(0)));
        assert_eq!(physical("1.5", 1_000_000, I64), Some(Ok(1_500_000)));
        // Twenty nines: binary64 reads this as 1.0.
        assert_eq!(physical("0.99999999999999999999", 1, I64), Some(Ok(0)));
        assert_eq!(physical("-0.5", 3, I64), Some(Ok(-2)));
        assert_eq!(physical("16#1.8#", 2, I64), Some(Ok(3)));
        assert_eq!(physical("1.0e-99999999999999999", 7, I64), Some(Ok(0)));
        assert_eq!(physical("0e99999999999999999", 7, I64), Some(Ok(0)));
        assert!(matches!(
            physical("1.0e99999999999999999", 7, I64),
            Some(Err(_))
        ));
        assert_eq!(physical("abc", 1, I64), None);
        assert_eq!(physical("-9223372036854775808", 1, I64), Some(Ok(i64::MIN)));
        assert_eq!(
            physical("-16#8000_0000_0000_0000#", 1, I64),
            Some(Ok(i64::MIN))
        );
        assert!(matches!(
            physical("-9223372036854775809", 1, I64),
            Some(Err(_))
        ));
    }
}
