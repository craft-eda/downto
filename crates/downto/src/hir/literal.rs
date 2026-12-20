//! Values of literals (LRM 15.5 to 15.8).
//!
//! The lexer checks the form of every literal and reports malformed ones.
//! Decoding computes the value of a well-formed literal and reports only
//! what the lexer cannot see: values beyond the representation (DT0103),
//! bit strings that do not fit their length (DT0020) and lengths beyond the
//! implementation limit (DT0021). A malformed literal decodes to
//! [`Literal::Error`] without a second diagnostic.
use super::bignum::{self, Big};
use crate::base::Name;
use std::fmt;

/// The longest bit string a length prefix may request.
pub const MAX_BIT_STRING: u128 = 1 << 20;

/// A decoded literal value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Literal {
    /// A universal integer. Literals are non-negative; the sign is an operator.
    Integer(i128),
    Real(Real),
    Char(char),
    String(String),
    /// The expanded value of a bit string literal: one character per element.
    BitString(String),
    Null,
    /// A literal the lexer reported or whose value could not be represented.
    Error,
}

impl Literal {
    /// The designator under which a character literal is looked up: an
    /// overloadable enumeration literal name, spelled as in the item tree
    /// (LRM 5.2.2.1, 9.3.2). None for other literals.
    pub fn designator(&self) -> Option<Name> {
        match self {
            Self::Char(c) => Some(Name::character(&format!("'{c}'"))),
            _ => None,
        }
    }
}

/// A universal real, compared by its bits so the HIR stays `Eq`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Real(u64);

impl Real {
    pub fn new(value: f64) -> Self {
        Self(value.to_bits())
    }
    pub fn value(self) -> f64 {
        f64::from_bits(self.0)
    }
}

impl fmt::Debug for Real {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.value())
    }
}

/// Why a well-formed literal has no value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiteralError {
    /// DT0103: beyond 128-bit integers or the finite range of reals.
    OutOfRange(&'static str),
    /// DT0020: dropping characters to meet the length would change the
    /// value; `needed: 0` for a signed empty value that cannot be extended.
    DoesNotFit { length: u128, needed: usize },
    /// DT0021: the length prefix exceeds [`MAX_BIT_STRING`]; `u128::MAX`
    /// for a length too large to represent and for a decimal value of more
    /// than [`MAX_BIT_STRING`] bits.
    TooLong(u128),
}

impl LiteralError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::OutOfRange(_) => "DT0103",
            Self::DoesNotFit { .. } => "DT0020",
            Self::TooLong(_) => "DT0021",
        }
    }
    pub fn message(&self) -> String {
        match self {
            Self::OutOfRange(what) => format!("{what} literal is out of the supported range"),
            Self::DoesNotFit { length, needed: 0 } => {
                format!("signed bit string has no leftmost character to extend to length {length}")
            }
            Self::DoesNotFit { length, needed } => format!(
                "bit string value needs {needed} characters and does not fit length {length}"
            ),
            // A length beyond 128 bits saturates and is not repeated.
            Self::TooLong(u128::MAX) => {
                format!("bit string length exceeds the implementation limit of {MAX_BIT_STRING}")
            }
            Self::TooLong(length) => format!(
                "bit string length {length} exceeds the implementation limit of {MAX_BIT_STRING}"
            ),
        }
    }
}

/// `Ok(value)`, `Err(Some(e))` for a diagnostic, `Err(None)` for a literal
/// the lexer already reported.
pub type Decoded = Result<Literal, Option<LiteralError>>;

/// Digits of `text` in `radix`, ignoring underscores. None if any character
/// is not such a digit or there are no digits.
fn digits(text: &str, radix: u32) -> Option<Vec<u32>> {
    let out: Option<Vec<u32>> = text
        .chars()
        .filter(|&c| c != '_')
        .map(|c| c.to_digit(radix))
        .collect();
    out.filter(|d| !d.is_empty())
}

/// An unsigned integer from digits, or None on overflow.
fn accumulate(digits: &[u32], radix: u32) -> Option<u128> {
    digits.iter().try_fold(0u128, |n, &d| {
        n.checked_mul(u128::from(radix))?.checked_add(u128::from(d))
    })
}

/// `E[+|-]digits` after a literal's value, as a signed exponent. A
/// saturated value stands for an exponent too large to matter.
fn exponent(text: &str) -> Option<i64> {
    if text.is_empty() {
        return Some(0);
    }
    let rest = text.strip_prefix(['e', 'E'])?;
    let (negative, rest) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let d = digits(rest, 10)?;
    let magnitude = d
        .iter()
        .try_fold(0i64, |n, &d| n.checked_mul(10)?.checked_add(i64::from(d)))
        .unwrap_or(i64::MAX);
    Some(if negative { -magnitude } else { magnitude })
}

fn integer(mantissa: u128, radix: u32, exponent: i64) -> Decoded {
    if exponent < 0 {
        return Err(None);
    }
    let mut value = mantissa;
    if value != 0 {
        for _ in 0..exponent {
            value = value
                .checked_mul(u128::from(radix))
                .ok_or(Some(LiteralError::OutOfRange("integer")))?;
        }
    }
    i128::try_from(value)
        .map(Literal::Integer)
        .map_err(|_| Some(LiteralError::OutOfRange("integer")))
}

/// The value `digits * base**exponent`, rounded once to the nearest double
/// with ties to even (LRM 15.5: abstract literals denote exact values).
/// `digits` are most significant first, each below `base` (2 to 16). A
/// value too small for the smallest subnormal rounds to zero; one beyond
/// the largest finite double is [`LiteralError::OutOfRange`]. This is the
/// one routine that turns real literals into floats.
pub fn real_value(digits: &[u32], base: u32, exponent: i64) -> Result<f64, LiteralError> {
    // Leading zeros do not count; trailing zeros move into the exponent.
    let start = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
    let end = digits
        .iter()
        .rposition(|&d| d != 0)
        .map_or(start, |i| i + 1);
    let trailing = digits.len() - end;
    let digits = &digits[start..end];
    if digits.is_empty() {
        return Ok(0.0);
    }
    let exponent = i128::from(exponent) + trailing as i128;
    // log2 of the value lies in [lo, hi).
    let log2 = f64::from(base).log2();
    let n = digits.len() as i128;
    let lo = (n - 1 + exponent) as f64 * log2;
    let hi = (n + exponent) as f64 * log2;
    let out_of_range = LiteralError::OutOfRange("real");
    if lo > 1025.0 {
        return Err(out_of_range);
    }
    if hi < -1076.0 {
        return Ok(0.0);
    }
    // Both bounds are now within a few thousand of zero.
    let mut num = Big::from_digits(digits, base);
    let mut den = Big::from_u64(1);
    if exponent >= 0 {
        num.mul_pow(base, exponent as u64);
    } else {
        den.mul_pow(base, (-exponent) as u64);
    }
    bignum::round_ratio(num, den).ok_or(out_of_range)
}

fn real(digits: &[u32], base: u32, exponent: i64) -> Decoded {
    real_value(digits, base, exponent)
        .map(|v| Literal::Real(Real::new(v)))
        .map_err(Some)
}

/// A decimal literal such as `1_000`, `1.5E-3` or `2E6`.
pub fn decimal(text: &str) -> Decoded {
    let split = text.find(['e', 'E']).unwrap_or(text.len());
    let (value, exp) = text.split_at(split);
    let exp = exponent(exp).ok_or(None)?;
    if let Some((whole, fraction)) = value.split_once('.') {
        let mut d = digits(whole, 10).ok_or(None)?;
        let fraction = digits(fraction, 10).ok_or(None)?;
        let scale = exp.saturating_sub(fraction.len() as i64);
        d.extend(fraction);
        return real(&d, 10, scale);
    }
    let d = digits(value, 10).ok_or(None)?;
    let mantissa = accumulate(&d, 10).ok_or(Some(LiteralError::OutOfRange("integer")))?;
    integer(mantissa, 10, exp)
}

/// A based literal such as `16#FF#`, `2#1.1#E3` or `8:17:`.
pub fn based(text: &str) -> Decoded {
    let open = text.find(['#', ':']).ok_or(None)?;
    let delimiter = &text[open..=open];
    let close = open + 1 + text[open + 1..].find(delimiter).ok_or(None)?;
    let base = digits(&text[..open], 10)
        .and_then(|d| accumulate(&d, 10))
        .filter(|b| (2..=16).contains(b))
        .ok_or(None)? as u32;
    let exp = exponent(&text[close + 1..]).ok_or(None)?;
    let value = &text[open + 1..close];
    match value.split_once('.') {
        None => {
            let d = digits(value, base).ok_or(None)?;
            let mantissa = accumulate(&d, base).ok_or(Some(LiteralError::OutOfRange("integer")))?;
            integer(mantissa, base, exp)
        }
        Some((whole, fraction)) => {
            let mut d = digits(whole, base).ok_or(None)?;
            let fraction = digits(fraction, base).ok_or(None)?;
            let scale = exp.saturating_sub(fraction.len() as i64);
            d.extend(fraction);
            real(&d, base, scale)
        }
    }
}

/// A character literal such as `'a'`.
pub fn character(text: &str) -> Decoded {
    let mut chars = text.chars();
    match (chars.next(), chars.next(), chars.next(), chars.next()) {
        (Some('\''), Some(c), Some('\''), None) => Ok(Literal::Char(c)),
        _ => Err(None),
    }
}

/// The content of a string literal delimited by `"` or `%`, with doubled
/// delimiters undoubled.
pub fn string(text: &str) -> Decoded {
    let delimiter = text.chars().next().filter(|c| matches!(c, '"' | '%'));
    let delimiter = delimiter.ok_or(None)?;
    let inner = text
        .strip_prefix(delimiter)
        .and_then(|t| t.strip_suffix(delimiter))
        .ok_or(None)?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == delimiter && chars.next() != Some(delimiter) {
            return Err(None);
        }
        out.push(c);
    }
    Ok(Literal::String(out))
}

/// A bit string literal such as `X"1_F"`, `12SX"F-"` or `8D"255"`, expanded
/// to one character per element (LRM 15.8).
pub fn bit_string(text: &str) -> Decoded {
    let quote = text.find(['"', '%']).ok_or(None)?;
    let delimiter = &text[quote..=quote];
    let value = text[quote + 1..].strip_suffix(delimiter).ok_or(None)?;
    if value.contains(delimiter) {
        return Err(None);
    }
    let prefix = &text[..quote];
    let spec_start = prefix.find(|c: char| c.is_ascii_alphabetic()).ok_or(None)?;
    let length = match &prefix[..spec_start] {
        "" => None,
        l => Some(
            digits(l, 10)
                .and_then(|d| accumulate(&d, 10))
                .unwrap_or(u128::MAX),
        ),
    };
    let spec = prefix[spec_start..].to_ascii_lowercase();
    let (signed, base) = match spec.as_bytes() {
        [b's', b] => (Some(true), *b),
        [b'u', b] => (Some(false), *b),
        [b] => (None, *b),
        _ => return Err(None),
    };
    let chars: Vec<char> = value.chars().filter(|&c| c != '_').collect();
    let expanded = match base {
        b'b' | b'o' | b'x' => {
            let (radix, bits) = match base {
                b'b' => (2, 1),
                b'o' => (8, 3),
                _ => (16, 4),
            };
            let mut out = String::with_capacity(chars.len() * bits);
            for c in chars {
                match c.to_digit(radix) {
                    Some(d) => {
                        for k in (0..bits).rev() {
                            out.push(if d >> k & 1 == 1 { '1' } else { '0' });
                        }
                    }
                    None if c.is_ascii_digit() => return Err(None),
                    None => (0..bits).for_each(|_| out.push(c)),
                }
            }
            out
        }
        b'd' if signed.is_none() => decimal_bits(&chars)?,
        _ => return Err(None),
    };
    let Some(length) = length else {
        return Ok(Literal::BitString(expanded));
    };
    if length > MAX_BIT_STRING {
        return Err(Some(LiteralError::TooLong(length)));
    }
    let length = length as usize;
    let n = expanded.chars().count();
    if length >= n {
        // A signed string extends with its leftmost character (LRM 15.8);
        // an empty one has none to extend with.
        if signed == Some(true) && n == 0 && length > 0 {
            return Err(Some(LiteralError::DoesNotFit {
                length: length as u128,
                needed: 0,
            }));
        }
        let fill = match signed {
            Some(true) => expanded.chars().next().unwrap_or('0'),
            _ => '0',
        };
        let mut out: String = std::iter::repeat_n(fill, length - n).collect();
        out.push_str(&expanded);
        return Ok(Literal::BitString(out));
    }
    let kept: String = expanded.chars().skip(n - length).collect();
    let fill = match signed {
        Some(true) => kept.chars().next(),
        _ => Some('0'),
    };
    if expanded.chars().take(n - length).any(|c| Some(c) != fill) {
        return Err(Some(LiteralError::DoesNotFit {
            length: length as u128,
            needed: n,
        }));
    }
    Ok(Literal::BitString(kept))
}

/// Decimal digits beyond which a value always needs more than
/// [`MAX_BIT_STRING`] bits: 10**315_653 > 2**(2**20).
const MAX_DECIMAL_DIGITS: usize = 315_653;

/// The binary digits of a decimal number without leading zeros; `0` for
/// zero and empty for no digits. A value of more than [`MAX_BIT_STRING`]
/// bits is DT0021. Converts 19 digits per step, so it is quadratic only in
/// the number of 64-bit limbs.
fn decimal_bits(chars: &[char]) -> Result<String, Option<LiteralError>> {
    let digits: Vec<u32> = chars
        .iter()
        .map(|c| c.to_digit(10))
        .collect::<Option<_>>()
        .ok_or(None)?;
    if digits.is_empty() {
        return Ok(String::new());
    }
    let start = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
    let digits = &digits[start..];
    if digits.is_empty() {
        return Ok("0".to_owned());
    }
    let too_long = Some(LiteralError::TooLong(u128::MAX));
    if digits.len() > MAX_DECIMAL_DIGITS {
        return Err(too_long);
    }
    let value = Big::from_digits(digits, 10);
    if u128::from(value.bits()) > MAX_BIT_STRING {
        return Err(too_long);
    }
    Ok(value.binary())
}
