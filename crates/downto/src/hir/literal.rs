//! Values of literals (LRM 15.5 to 15.8).
//!
//! The lexer checks the form of every literal and reports malformed ones.
//! Decoding computes the value of a well-formed literal and reports only
//! what the lexer cannot see: values beyond the representation (DT0103),
//! bit strings that do not fit their length (DT0020) and lengths beyond the
//! implementation limit (DT0021). A malformed literal decodes to
//! [`Literal::Error`] without a second diagnostic.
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
    /// DT0020: dropping characters to meet the length would change the value.
    DoesNotFit { length: u128, needed: usize },
    /// DT0021: the length prefix exceeds [`MAX_BIT_STRING`]; `u128::MAX`
    /// for a length too large to represent.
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

fn real(value: f64) -> Decoded {
    if value.is_finite() {
        Ok(Literal::Real(Real::new(value)))
    } else {
        Err(Some(LiteralError::OutOfRange("real")))
    }
}

/// A decimal literal such as `1_000`, `1.5E-3` or `2E6`.
pub fn decimal(text: &str) -> Decoded {
    let split = text.find(['e', 'E']).unwrap_or(text.len());
    let (value, exp) = text.split_at(split);
    let exp = exponent(exp).ok_or(None)?;
    if let Some((whole, fraction)) = value.split_once('.') {
        digits(whole, 10).ok_or(None)?;
        digits(fraction, 10).ok_or(None)?;
        let cleaned: String = text.chars().filter(|&c| c != '_').collect();
        return real(cleaned.parse::<f64>().map_err(|_| None)?);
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
            let whole = digits(whole, base).ok_or(None)?;
            let fraction = digits(fraction, base).ok_or(None)?;
            let mantissa = whole
                .iter()
                .chain(&fraction)
                .fold(0f64, |v, &d| v * f64::from(base) + f64::from(d));
            let scale = exp
                .saturating_sub(fraction.len() as i64)
                .clamp(-100_000, 100_000);
            real(mantissa * f64::from(base).powi(scale as i32))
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
        b'd' if signed.is_none() => decimal_bits(&chars).ok_or(None)?,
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

/// The binary digits of a decimal number without leading zeros; `0` for
/// zero. Works on digit vectors, so any number of digits converts.
fn decimal_bits(chars: &[char]) -> Option<String> {
    let mut number: Vec<u32> = chars
        .iter()
        .map(|c| c.to_digit(10))
        .collect::<Option<_>>()?;
    if number.is_empty() {
        return Some(String::new());
    }
    let mut bits = Vec::new();
    let mut start = number.iter().position(|&d| d != 0).unwrap_or(number.len());
    while start < number.len() {
        let mut carry = 0;
        for d in &mut number[start..] {
            let v = carry * 10 + *d;
            *d = v / 2;
            carry = v % 2;
        }
        bits.push(if carry == 1 { '1' } else { '0' });
        while start < number.len() && number[start] == 0 {
            start += 1;
        }
    }
    if bits.is_empty() {
        bits.push('0');
    }
    Some(bits.iter().rev().collect())
}
