//! The intrinsics of MATH_REAL (LRM 16.6). The formal semantics of the
//! package is the mathematical definition of each function together with
//! its declaration (16.6 b); the bundled body is a guideline, not normative
//! (G.1.2).
//!
//! SIGN, CEIL, FLOOR, ROUND, TRUNC, REALMAX and REALMIN have exactly one
//! correct result for every argument, a value of REAL, and return it: ROUND
//! rounds a halfway value away from 0.0 as its declaration says. The
//! guideline body departs from these definitions for some arguments, which
//! a call with intrinsics off shows: ROUND adds 0.5 and rounds the sum, and
//! CEIL, FLOOR and ROUND return an argument of magnitude at least
//! REAL(INTEGER'HIGH) unchanged.
//!
//! "MOD" has no exactly representable result for some arguments; the
//! accuracy required is only the precision of the floating types (16.6 d,
//! 5.2.5.1). Its intrinsic follows the body step for step with the
//! operations the interpreter uses, so it returns what the body returns,
//! bit for bit, and leaves to the body the calls on which the body reports
//! an assertion or fails. No function here uses a platform library: each
//! is exact or built from correctly rounded binary64 operations, so results
//! are the same on every platform.
use super::table::RealOp;
use crate::eval::ops::{self, Arith};
use crate::eval::value::{Real, Value};

/// INTEGER'HIGH of the bundled package STANDARD, the bound past which
/// the bodies of CEIL and FLOOR return their argument.
const LARGE: f64 = i32::MAX as f64;

pub(super) fn eval(op: RealOp, args: &[Value]) -> Option<Value> {
    let x = |i: usize| args.get(i).and_then(Value::real).map(Real::get);
    let r = match op {
        RealOp::Sign => sign(x(0)?),
        RealOp::Ceil => x(0)?.ceil(),
        RealOp::Floor => x(0)?.floor(),
        // Halfway values away from zero, as the declaration says.
        RealOp::Round => x(0)?.round(),
        RealOp::Trunc => x(0)?.trunc(),
        RealOp::Mod => modulo(x(0)?, x(1)?)?,
        RealOp::Realmax => {
            let (a, b) = (x(0)?, x(1)?);
            if a >= b { a } else { b }
        }
        RealOp::Realmin => {
            let (a, b) = (x(0)?, x(1)?);
            if a <= b { a } else { b }
        }
    };
    Some(Value::Real(Real::new(r)))
}

/// A floating-point operation as the interpreter performs it; a result
/// that is not finite is an error there, so the body answers.
fn arith(op: Arith, a: f64, b: f64) -> Option<f64> {
    ops::real(op, a, b).ok().map(Real::get)
}

/// `REAL(INTEGER(x))`, with the conversion the interpreter applies (LRM
/// 9.3.6), for `|x|` below `LARGE`.
fn integral(x: f64) -> Option<f64> {
    let i = ops::round(x, (i64::from(i32::MIN), i64::from(i32::MAX))).ok()?;
    Some(ops::to_real(i).get())
}

fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// CEIL as its body computes it, for "MOD".
fn ceil(x: f64) -> Option<f64> {
    if x.abs() >= LARGE {
        return Some(x);
    }
    let rd = integral(x)?;
    if rd == x {
        return Some(x);
    }
    if x > 0.0 {
        if rd >= x {
            Some(rd)
        } else {
            arith(Arith::Add, rd, 1.0)
        }
    } else if x == 0.0 {
        Some(0.0)
    } else if rd <= x {
        arith(Arith::Add, rd, 1.0)
    } else {
        Some(rd)
    }
}

/// FLOOR as its body computes it, for "MOD".
fn floor(x: f64) -> Option<f64> {
    if x.abs() >= LARGE {
        return Some(x);
    }
    let rd = integral(x)?;
    if rd == x {
        return Some(x);
    }
    if x > 0.0 {
        if rd <= x {
            Some(rd)
        } else {
            arith(Arith::Sub, rd, 1.0)
        }
    } else if x == 0.0 {
        Some(0.0)
    } else if rd >= x {
        arith(Arith::Sub, rd, 1.0)
    } else {
        Some(rd)
    }
}

/// "MOD". A zero divisor fails an assertion of severity ERROR in the body:
/// the body answers.
fn modulo(x: f64, y: f64) -> Option<f64> {
    if y == 0.0 {
        return None;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let q = arith(Arith::Div, ax, ay)?;
    let step = |f: fn(f64) -> Option<f64>| arith(Arith::Mul, f(q)?, ay);
    match (x < 0.0, y < 0.0) {
        (true, true) => arith(Arith::Add, x, step(floor)?),
        (true, false) => arith(Arith::Add, x, step(ceil)?),
        (false, true) => arith(Arith::Sub, x, step(ceil)?),
        (false, false) => arith(Arith::Sub, x, step(floor)?),
    }
}
