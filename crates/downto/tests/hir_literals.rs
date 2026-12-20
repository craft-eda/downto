//! Literal decoding: correctly rounded reals in every base, bit string
//! limits and the signed empty bit string.
use downto::hir::literal::{self, Literal, LiteralError};
use std::time::{Duration, Instant};

mod common;
use common::mutate::Rng;

fn real(text: &str) -> Result<f64, Option<LiteralError>> {
    let decoded = if text.contains(['#', ':']) {
        literal::based(text)
    } else {
        literal::decimal(text)
    };
    match decoded? {
        Literal::Real(r) => Ok(r.value()),
        other => panic!("{text}: not a real: {other:?}"),
    }
}

fn bits(text: &str) -> u64 {
    real(text)
        .unwrap_or_else(|e| panic!("{text}: {e:?}"))
        .to_bits()
}

/// Hard cases, each with the correctly rounded value.
#[test]
fn reals_round_once_to_nearest_even() {
    let one_ulp = f64::from_bits(1f64.to_bits() + 1);
    let fraction = |bits: &str| format!("2#1.{bits}#");
    let cases: Vec<(String, f64)> = vec![
        ("10#0.3#".into(), 0.3),
        ("10#1.0#E-300".into(), 1e-300),
        ("10#1.0#E300".into(), 1e300),
        ("10#1.7976931348623157#E308".into(), f64::MAX),
        ("1.7976931348623157E308".into(), f64::MAX),
        (format!("2#1.{}#", "0".repeat(1100)), 1.0),
        (format!("10#1.{}#", "0".repeat(320)), 1.0),
        (format!("1.{}", "0".repeat(400)), 1.0),
        // 2**-1064 is subnormal.
        ("16#1.0#E-266".into(), f64::from_bits(1 << 10)),
        // The smallest subnormal, and half of it rounding to even (zero).
        ("2#1.0#E-1074".into(), f64::from_bits(1)),
        ("2#1.0#E-1075".into(), 0.0),
        ("2#1.1#E-1075".into(), f64::from_bits(1)),
        ("4.9406564584124654E-324".into(), f64::from_bits(1)),
        ("2.4703282292062328E-324".into(), f64::from_bits(1)),
        ("2.4703282292062327E-324".into(), 0.0),
        // 54 fraction bits: 1 + 3 * 2**-54 rounds up to 1 + 2**-52.
        (fraction(&format!("{}11", "0".repeat(52))), one_ulp),
        // Exactly halfway: ties to even.
        (fraction(&format!("{}1", "0".repeat(52))), 1.0),
        (
            fraction(&format!("{}11", "0".repeat(51))),
            f64::from_bits(1f64.to_bits() + 2),
        ),
        // Just above halfway rounds up.
        (
            fraction(&format!("{}1{}1", "0".repeat(52), "0".repeat(200))),
            one_ulp,
        ),
        ("3#0.1#".into(), 1.0 / 3.0),
        ("7#0.1#".into(), 1.0 / 7.0),
        ("16#F.8#".into(), 15.5),
        ("2#1.1#E3".into(), 12.0),
        ("16#0.1#E-1".into(), 1.0 / 256.0),
        ("0.1".into(), 0.1),
        ("123.456E-7".into(), 123.456e-7),
        ("0.0".into(), 0.0),
        ("16#0.0#E-9999".into(), 0.0),
        ("2#0.0#E9999".into(), 0.0),
        ("8.98846567431158E307".into(), 8.98846567431158e307),
        // The largest value that rounds to f64::MAX rather than overflowing.
        ("1.797693134862315807E308".into(), f64::MAX),
    ];
    for (text, expected) in &cases {
        assert_eq!(bits(text), expected.to_bits(), "{text}");
    }
}

#[test]
fn reals_beyond_the_largest_float_are_out_of_range() {
    for text in [
        "1.0E400",
        "1.797693134862315808E308",
        "2#1.0#E1024",
        "16#1.0#E256",
        "10#1.0#E99999999999999999999",
    ]
    .into_iter()
    .map(str::to_owned)
    // Halfway between f64::MAX and 2**1024 ties to even: overflow.
    .chain([format!("2#1.{}#E1023", "1".repeat(53))])
    {
        let text = text.as_str();
        assert_eq!(
            real(text),
            Err(Some(LiteralError::OutOfRange("real"))),
            "{text}"
        );
    }
    // Rounding down from just below the overflow threshold stays finite.
    let below = format!("2#1.{}0111#E1023", "1".repeat(52));
    assert_eq!(bits(&below), f64::MAX.to_bits());
}

/// Based literals in base 10 decode exactly like the decimal literal with
/// the same digits; both agree with Rust's correctly rounded parser.
#[test]
fn base_ten_matches_decimal_literals() {
    let mut rng = Rng(0x00C0_FFEE_1234_5678);
    for _ in 0..20_000 {
        let whole_len = 1 + rng.below(20);
        let frac_len = 1 + rng.below(25);
        let digit = |rng: &mut Rng| char::from(b'0' + rng.below(10) as u8);
        let whole: String = (0..whole_len).map(|_| digit(&mut rng)).collect();
        let frac: String = (0..frac_len).map(|_| digit(&mut rng)).collect();
        let exp = rng.below(700) as i64 - 350;
        let decimal = format!("{whole}.{frac}E{exp}");
        let based = format!("10#{whole}.{frac}#E{exp}");
        let oracle: f64 = format!("{whole}.{frac}e{exp}").parse().unwrap();
        for text in [&decimal, &based] {
            if oracle.is_infinite() {
                assert_eq!(
                    real(text),
                    Err(Some(LiteralError::OutOfRange("real"))),
                    "{text}"
                );
            } else {
                assert_eq!(bits(text), oracle.to_bits(), "{text}");
            }
        }
    }
}

/// `digits * base**exponent` as an exact decimal string, for bases whose
/// powers have finite decimal expansions (2, 4, 5, 8, 10 and 16).
fn exact_decimal(mantissa: u128, base: u32, exponent: i32) -> String {
    // Little-endian decimal digits of a growing integer.
    let mut digits: Vec<u32> = mantissa
        .to_string()
        .bytes()
        .rev()
        .map(|b| u32::from(b - b'0'))
        .collect();
    let mul = |digits: &mut Vec<u32>, m: u32| {
        let mut carry = 0;
        for d in digits.iter_mut() {
            let v = *d * m + carry;
            *d = v % 10;
            carry = v / 10;
        }
        while carry > 0 {
            digits.push(carry % 10);
            carry /= 10;
        }
    };
    let text = |digits: &Vec<u32>| {
        digits
            .iter()
            .rev()
            .map(|d| char::from(b'0' + *d as u8))
            .collect::<String>()
    };
    if exponent >= 0 {
        for _ in 0..exponent {
            mul(&mut digits, base);
        }
        return text(&digits);
    }
    // base**-k = (10 / base)**k / 10**k when base divides a power of ten.
    let (factor, scale) = match base {
        2 => (5, 1),
        4 => (25, 2),
        5 => (2, 1),
        8 => (125, 3),
        10 => (1, 1),
        16 => (625, 4),
        _ => unreachable!(),
    };
    for _ in 0..-exponent {
        mul(&mut digits, factor);
    }
    format!("{}e-{}", text(&digits), scale * -exponent)
}

/// Random literals in bases with finite decimal expansions match Rust's
/// parse of their exact decimal value, including subnormals and overflow.
#[test]
fn based_reals_match_exact_decimal_values() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    for _ in 0..3_000 {
        let base = [2u32, 4, 5, 8, 10, 16][rng.below(6)];
        let len = 1 + rng.below(24);
        let digits: Vec<u32> = (0..len).map(|_| rng.below(base as usize) as u32).collect();
        let span = match base {
            2 => 1100,
            4 | 5 => 550,
            8 => 370,
            10 => 330,
            _ => 280,
        };
        let exponent = rng.below(2 * span) as i32 - span as i32;
        let point = 1 + rng.below(len);
        let text: String = digits
            .iter()
            .map(|&d| std::char::from_digit(d, base).unwrap())
            .collect();
        let (whole, frac) = text.split_at(point);
        let frac = if frac.is_empty() { "0" } else { frac };
        // The value is all digits as an integer, scaled by the fraction.
        let mantissa = format!("{whole}{frac}").chars().fold(0u128, |n, c| {
            n * u128::from(base) + u128::from(c.to_digit(base).unwrap())
        });
        let shift = frac.len() as i32;
        let literal = format!("{base}#{whole}.{frac}#E{exponent}");
        let oracle: f64 = exact_decimal(mantissa, base, exponent - shift)
            .parse()
            .unwrap();
        if oracle.is_infinite() {
            assert_eq!(
                real(&literal),
                Err(Some(LiteralError::OutOfRange("real"))),
                "{literal}"
            );
        } else {
            assert_eq!(bits(&literal), oracle.to_bits(), "{literal}");
        }
    }
}

/// Every finite float written exactly in hexadecimal decodes to itself.
#[test]
fn hexadecimal_reals_round_trip() {
    let mut rng = Rng(0xDEAD_BEEF_0000_0007);
    for _ in 0..20_000 {
        let value = f64::from_bits(rng.next() & !(1 << 63));
        if !value.is_finite() || value == 0.0 {
            continue;
        }
        let bits_of = value.to_bits();
        let exp = (bits_of >> 52) as i64;
        let mantissa = bits_of & ((1 << 52) - 1);
        let (significand, e2) = if exp == 0 {
            (mantissa, -1074)
        } else {
            (mantissa | 1 << 52, exp - 1075)
        };
        // significand * 2**e2 = 0x{significand} * 16**(e2 / 4) * 2**(e2 % 4).
        let shifted = u128::from(significand) << e2.rem_euclid(4);
        let literal = format!("16#{shifted:X}.0#E{}", e2.div_euclid(4));
        assert_eq!(bits(&literal), bits_of, "{literal}");
    }
}

#[test]
fn exponents_and_mantissas_of_any_size_terminate_quickly() {
    let start = Instant::now();
    for text in [
        format!("1.{}E-400", "0".repeat(100_000)),
        format!("2#1.{}1#E99999", "0".repeat(50_000)),
        format!("10#{}.5#E-99999", "9".repeat(20_000)),
        "1.0E-99999999999999999999".to_string(),
    ] {
        let _ = real(&text);
    }
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "{:?}",
        start.elapsed()
    );
}

/// Decimal bit strings convert in near-linear time and are capped at the
/// implementation limit on bit string length.
#[test]
fn decimal_bit_strings_are_capped() {
    // 315_654 decimal digits always need more than 2**20 bits.
    let over = format!("D\"{}\"", "9".repeat(315_654));
    assert_eq!(
        literal::bit_string(&over),
        Err(Some(LiteralError::TooLong(u128::MAX)))
    );
    let start = Instant::now();
    let big = format!("D\"{}\"", "7".repeat(30_000));
    let Ok(Literal::BitString(b)) = literal::bit_string(&big) else {
        panic!("not a bit string");
    };
    assert_eq!(b.len(), 99_658);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    // Leading zeros do not count towards the cap.
    let zeros = format!("D\"{}1\"", "0".repeat(400_000));
    assert_eq!(
        literal::bit_string(&zeros),
        Ok(Literal::BitString("1".into()))
    );
}

/// LRM 15.8 pads a signed bit string with copies of its leftmost
/// character; an empty value has none, so a nonzero length is DT0020.
#[test]
fn signed_empty_bit_strings_cannot_be_extended() {
    assert_eq!(
        literal::bit_string("7SB\"\""),
        Err(Some(LiteralError::DoesNotFit {
            length: 7,
            needed: 0
        }))
    );
    assert_eq!(
        literal::bit_string("0SB\"\""),
        Ok(Literal::BitString(String::new()))
    );
    assert_eq!(
        literal::bit_string("SX\"\""),
        Ok(Literal::BitString(String::new()))
    );
    assert_eq!(
        literal::bit_string("3UB\"\""),
        Ok(Literal::BitString("000".into()))
    );
}
