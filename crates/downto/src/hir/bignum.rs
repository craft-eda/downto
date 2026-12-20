//! A small unsigned big integer for exact literal decoding: just enough
//! arithmetic to round a rational to the nearest float and to convert
//! decimal bit strings to binary.
use std::cmp::Ordering;

/// Little-endian 64-bit limbs without trailing zero limbs; zero is empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Big(Vec<u64>);

impl Big {
    pub fn from_u64(value: u64) -> Self {
        let mut b = Self(vec![value]);
        b.trim();
        b
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// The number of significant bits; 0 for zero.
    pub fn bits(&self) -> u64 {
        match self.0.last() {
            Some(top) => 64 * (self.0.len() as u64 - 1) + u64::from(64 - top.leading_zeros()),
            None => 0,
        }
    }

    /// `self = self * m + a`.
    pub fn mul_add(&mut self, m: u64, a: u64) {
        let mut carry = u128::from(a);
        for limb in &mut self.0 {
            let v = u128::from(*limb) * u128::from(m) + carry;
            *limb = v as u64;
            carry = v >> 64;
        }
        if carry > 0 {
            self.0.push(carry as u64);
        }
        self.trim();
    }

    /// The value of `digits` (most significant first) in `base`.
    pub fn from_digits(digits: &[u32], base: u32) -> Self {
        let (chunk, power) = chunk(base);
        let mut out = Self::default();
        for group in digits.chunks(chunk) {
            let value = group
                .iter()
                .fold(0u64, |n, &d| n * u64::from(base) + u64::from(d));
            let m = if group.len() == chunk {
                power
            } else {
                u64::from(base).pow(group.len() as u32)
            };
            out.mul_add(m, value);
        }
        out
    }

    /// `self * base**exponent`.
    pub fn mul_pow(&mut self, base: u32, mut exponent: u64) {
        let (chunk, power) = chunk(base);
        while exponent >= chunk as u64 {
            self.mul_add(power, 0);
            exponent -= chunk as u64;
        }
        if exponent > 0 {
            self.mul_add(u64::from(base).pow(exponent as u32), 0);
        }
    }

    pub fn shl(&mut self, bits: u64) {
        if self.is_zero() {
            return;
        }
        let limbs = (bits / 64) as usize;
        let rest = (bits % 64) as u32;
        if rest > 0 {
            let mut carry = 0;
            for limb in &mut self.0 {
                let next = *limb >> (64 - rest);
                *limb = *limb << rest | carry;
                carry = next;
            }
            if carry > 0 {
                self.0.push(carry);
            }
        }
        self.0.splice(0..0, std::iter::repeat_n(0, limbs));
    }

    /// `self >>= 1`.
    pub fn shr1(&mut self) {
        let mut carry = 0;
        for limb in self.0.iter_mut().rev() {
            let next = *limb & 1;
            *limb = *limb >> 1 | carry << 63;
            carry = next;
        }
        self.trim();
    }

    /// `self -= other`; requires `self >= other`.
    pub fn sub(&mut self, other: &Self) {
        let mut borrow = false;
        for (i, limb) in self.0.iter_mut().enumerate() {
            let o = other.0.get(i).copied().unwrap_or(0);
            let (v, b1) = limb.overflowing_sub(o);
            let (v, b2) = v.overflowing_sub(u64::from(borrow));
            *limb = v;
            borrow = b1 || b2;
            if !borrow && i + 1 >= other.0.len() {
                break;
            }
        }
        self.trim();
    }

    /// The binary digits without leading zeros; empty for zero.
    pub fn binary(&self) -> String {
        let mut out = String::with_capacity(self.bits() as usize);
        for (i, limb) in self.0.iter().rev().enumerate() {
            let width = if i == 0 {
                64 - limb.leading_zeros()
            } else {
                64
            };
            for k in (0..width).rev() {
                out.push(if limb >> k & 1 == 1 { '1' } else { '0' });
            }
        }
        out
    }
}

impl PartialOrd for Big {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Big {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

/// The most digits of `base` that fit a limb, and `base` to that power.
fn chunk(base: u32) -> (usize, u64) {
    let mut n = 0;
    let mut power: u64 = 1;
    while let Some(p) = power.checked_mul(u64::from(base)) {
        power = p;
        n += 1;
    }
    (n, power)
}

/// `num / den` rounded once to the nearest double, ties to even, with
/// subnormals; None if it rounds beyond the largest finite double. Both
/// must be nonzero.
pub fn round_ratio(mut num: Big, mut den: Big) -> Option<f64> {
    // Scale so the quotient has 55 or 56 bits.
    let shift = 55 - (num.bits() as i64 - den.bits() as i64);
    if shift >= 0 {
        num.shl(shift as u64);
    } else {
        den.shl((-shift) as u64);
    }
    let mut q: u64 = 0;
    den.shl(56);
    for i in (0..=56).rev() {
        if num >= den {
            num.sub(&den);
            q |= 1 << i;
        }
        den.shr1();
    }
    let sticky = !num.is_zero();
    // value = (q + sticky fraction) * 2**-shift, with 2**e2 <= value.
    let e2 = 63 - i64::from(q.leading_zeros()) - shift;
    let ulp = e2.max(-1022) - 52;
    let drop = ulp + shift;
    let (mut m, rest, half) = if drop >= 64 {
        (0, q, None)
    } else {
        let mask = (1u64 << drop) - 1;
        (q >> drop, q & mask, Some(1u64 << (drop - 1)))
    };
    let up = match half {
        // Everything is dropped and q < 2**56 <= half of 2**drop.
        None => false,
        Some(half) => rest > half || (rest == half && (sticky || m & 1 == 1)),
    };
    if up {
        m += 1;
    }
    let mut exp = ulp;
    if m == 1 << 53 {
        m >>= 1;
        exp += 1;
    }
    if m == 0 {
        return Some(0.0);
    }
    if m < 1 << 52 {
        // Subnormal: exp is -1074.
        return Some(f64::from_bits(m));
    }
    let biased = exp + 52 + 1023;
    if biased >= 2047 {
        return None;
    }
    Some(f64::from_bits((biased as u64) << 52 | (m - (1 << 52))))
}
