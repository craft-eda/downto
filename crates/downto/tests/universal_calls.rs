//! Random calls of the predefined functions and operators of the universal
//! types, with their values (LRM 1076-2008 5.2.6, 9.3.6, 9.5, 12.5, 16.3).
//!
//! The operands are literals, quotients of physical values, attributes and
//! operations of them, with one, two and three integer, floating-point and
//! physical types visible. A relation of two of them and TO_STRING of one have
//! an interpretation that converts nothing, so they are legal whatever types
//! are visible, as is an operation where a constant has a type of its own. The
//! generator computes the values.
use downto::SourceId;
use downto::api::{ElabRequest, Session};
use std::fmt::Write as _;

mod common;
use common::mutate::Rng;

/// An integer expression, or one of halves for a floating-point type, with its
/// value in units of one and of a half.
fn operand(r: &mut Rng, real: bool, depth: usize) -> (String, i64) {
    if depth == 0 || r.below(4) == 0 {
        let v = r.below(9) as i64;
        return match (real, r.below(4)) {
            (true, _) => (format!("{}.{}", v / 2, v % 2 * 5), v),
            (false, 0) => (format!("({v} ns / 1 ns)"), v),
            (false, 1) => (format!("({} ps / b)", v * 1000), v),
            (false, 2) => ("v'length".into(), 4),
            _ => (v.to_string(), v),
        };
    }
    let (a, x) = operand(r, real, depth - 1);
    let (b, y) = operand(r, real, depth - 1);
    match r.below(7) {
        0 | 1 => (format!("minimum({a}, {b})"), x.min(y)),
        2 | 3 => (format!("maximum({a}, {b})"), x.max(y)),
        4 => (format!("({a} + {b})"), x + y),
        5 => (format!("({a} - {b})"), x - y),
        _ if r.below(2) == 0 => (format!("(-{a})"), -x),
        _ => (format!("(abs {a})"), x.abs()),
    }
}

/// The values of the constants of a random architecture, with its text.
fn source(seed: u64) -> (String, Vec<String>) {
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut types = Vec::new();
    let mut integers = vec!["integer".to_owned()];
    let mut reals = vec!["real".to_owned()];
    for n in 0..r.below(3) {
        integers.push(format!("n{n}"));
        types.push(format!("  type n{n} is range -{0} to {0};\n", 1000 * (n + 1)));
    }
    for n in 0..r.below(3) {
        reals.push(format!("r{n}"));
        types.push(format!("  type r{n} is range -{0}.0 to {0}.0;\n", 1000 * (n + 1)));
    }
    for n in 0..r.below(3) {
        types.push(format!(
            "  type p{n} is range 0 to 1000 units u{n}; k{n} = 10 u{n}; end units;\n"
        ));
    }
    for i in (1..types.len()).rev() {
        types.swap(i, r.below(i + 1));
    }
    let mut text = "entity top is\n  port (v : in bit_vector(3 downto 0));\nend entity;\n\
                    architecture rtl of top is\n"
        .to_owned();
    text.extend(types);
    text.push_str("  constant b : time := 1 ns;\n");
    let mut want = Vec::new();
    for at in 0..25 {
        let real = r.below(2) == 0;
        let (a, x) = operand(&mut r, real, 3);
        let (mark, init, value) = match r.below(3) {
            0 if !real => ("string", format!("to_string({a})"), format!("\"{x}\"")),
            0 | 1 => {
                let (b, y) = operand(&mut r, real, 3);
                let (op, v) = match r.below(6) {
                    0 => ("=", x == y),
                    1 => ("/=", x != y),
                    2 => ("<", x < y),
                    3 => ("<=", x <= y),
                    4 => (">", x > y),
                    _ => (">=", x >= y),
                };
                ("boolean", format!("{a} {op} {b}"), v.to_string())
            }
            _ => {
                let list = if real { &reals } else { &integers };
                let sign = if x < 0 { "-" } else { "" };
                let value = match real {
                    true => format!("{sign}{}.{}", x.abs() / 2, x.abs() % 2 * 5),
                    false => x.to_string(),
                };
                (list[r.below(list.len())].as_str(), a, value)
            }
        };
        let _ = writeln!(text, "  constant c{at} : {mark} := {init};");
        let range = match mark {
            "string" => format!("(1 to {})", value.len() - 2),
            _ => String::new(),
        };
        let line = format!("constant c{at} : {mark}{range} = {value} {range}");
        want.push(line.trim_end().to_owned());
    }
    text.push_str("begin\nend architecture;\n");
    (text, want)
}

/// Every constant has its value without a diagnostic, twice alike.
/// `FUZZ_DESIGNS` sets the number of sources for a larger run.
#[test]
fn values_of_random_universal_calls() {
    let sources = std::env::var("FUZZ_DESIGNS").ok();
    let sources = sources.and_then(|s| s.parse().ok()).unwrap_or(100);
    let mut used = Session::default();
    let mut wrong = Vec::new();
    for seed in 1..=sources {
        let (text, want) = source(seed);
        let mut s = Session::default();
        s.set_file(SourceId(0), "t.vhd", "work", text.clone());
        used.set_file(SourceId(0), "t.vhd", "work", text.clone());
        let e = s.elab(&ElabRequest::new("work", "top")).expect("root");
        let dump = downto::dump::elab(&e);
        let given: Vec<&str> = (dump.lines().map(str::trim))
            .filter(|l| l.starts_with("constant c"))
            .collect();
        for (g, w) in given.iter().zip(&want) {
            if g != w {
                wrong.push(format!("seed {seed}: {g}, not {w}"));
            }
        }
        let same = given.len() == want.len() && e.diagnostics.is_empty();
        if !same || !wrong.is_empty() {
            wrong.push(format!("seed {seed}: {:#?}\n{text}", e.diagnostics));
            break;
        }
        let again = used.elab(&ElabRequest::new("work", "top")).expect("root");
        assert_eq!(downto::dump::elab(&again), dump, "seed {seed}");
        let design = s.design(&ElabRequest::new("work", "top")).expect("root");
        assert!(design.diagnostics.is_empty(), "seed {seed}: {:#?}", design.diagnostics);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
