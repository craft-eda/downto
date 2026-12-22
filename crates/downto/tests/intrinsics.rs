//! The intrinsics of the bundled IEEE packages against the package bodies
//! they replace. Wherever a body exists, evaluation with intrinsics and
//! evaluation with every body interpreted (`--no-intrinsics`) give the same
//! values, bounds and directions, warnings and errors: over every fixture
//! of the eval stage, over the corpus and the bundled libraries, and over
//! generated calls of every function that has an intrinsic. Evaluations
//! that reach a limit of the interpreter are exempt, since an intrinsic
//! and its body may reach it at different points; only the inputs that
//! test the limits reach one.
//! So are the arguments on which the guideline body of a MATH_REAL
//! function departs from the definition the intrinsic follows (LRM 16.6 b,
//! G.1.2).
use craft_lit::{Invocation, Output, Tool};
use downto::SourceId;
use downto::api::{EvalReport, Intrinsics, Session};
use std::fmt::Write as _;
use std::path::Path;

mod common;
use common::corpus::designs;
use common::pool;

fn session(files: &[(String, String, String)], intrinsics: Intrinsics) -> Session {
    let mut s = Session::default();
    s.set_intrinsics(intrinsics);
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, text.as_str());
    }
    s
}

/// Everything a report shows: each evaluated declaration with its value,
/// bounds and direction, then each diagnostic with its related notes, and
/// the counts of constants by staticness (LRM 9.4.2, 9.4.3) and of
/// deferred ones by reason.
fn render(report: &EvalReport) -> String {
    let mut out = downto::dump::eval(report, None);
    writeln!(out, "{:?}\n{:?}", report.metrics, report.bundled_metrics).unwrap();
    for (path, d) in report
        .exprs
        .types
        .diagnostics
        .iter()
        .chain(&report.exprs.types.bundled)
    {
        writeln!(out, "{path}: {d:?}").unwrap();
    }
    out
}

/// The first line on which two renderings differ, with its neighbours.
fn first_difference(a: &str, b: &str) -> String {
    let (la, lb): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let i = la
        .iter()
        .zip(&lb)
        .position(|(x, y)| x != y)
        .unwrap_or(la.len().min(lb.len()));
    format!(
        "line {}:\n  with intrinsics: {:?}\n  bodies only:     {:?}",
        i + 1,
        la.get(i),
        lb.get(i)
    )
}

/// The bodies lowered and the files parsed by one evaluation.
#[derive(Clone, Copy, Default, Debug)]
struct Work {
    lowered: usize,
    parsed: usize,
}

fn evaluate(files: &[(String, String, String)], bundled: bool, i: Intrinsics) -> (String, Work) {
    let s = session(files, i);
    let text = render(&s.eval(bundled));
    let runs = s.take_executions();
    let count = |q: &str| runs.get(q).copied().unwrap_or(0);
    let work = Work {
        lowered: count("ir_body"),
        parsed: count("parse"),
    };
    (text, work)
}

/// Evaluate `files` both ways; the rendering with intrinsics, and the
/// work each way.
fn both(files: &[(String, String, String)], bundled: bool) -> Result<(String, Work, Work), String> {
    let (a, on) = evaluate(files, bundled, Intrinsics::On);
    let (b, off) = evaluate(files, bundled, Intrinsics::Off);
    if a != b {
        return Err(first_difference(&a, &b));
    }
    Ok((a, on, off))
}

/// Run the built tool in a fresh directory holding `files`.
fn run_tool(args: &[String], files: &[(&String, &String)], dir: &Path) -> Output {
    let _ = std::fs::remove_dir_all(dir);
    for (name, text) in files {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, text).unwrap();
    }
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_downto"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(dir);
    Output {
        status: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// The tool, run with intrinsics and again with `--no-intrinsics`: the
/// output of the first if both agree in status, standard output and
/// standard error, else a failure that shows the difference.
fn tool_both_ways(inv: &Invocation) -> Output {
    let files: Vec<(&String, &String)> = inv.files.iter().collect();
    // Fixtures run at the same time; each run has a directory of its own.
    static RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let base = std::env::temp_dir().join(format!(
        "downto-intrinsics-{}-{}-{:x}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        files.iter().fold(0u64, |h, (n, t)| {
            n.bytes()
                .chain(t.bytes())
                .fold(h, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
        })
    ));
    let on = run_tool(&inv.args, &files, &base.join("on"));
    let mut off_args = inv.args.clone();
    let at = off_args
        .iter()
        .position(|a| a == "eval")
        .map_or(0, |i| i + 1);
    off_args.insert(at, "--no-intrinsics".to_owned());
    let off = run_tool(&off_args, &files, &base.join("off"));
    if (on.status, &on.stdout, &on.stderr) != (off.status, &off.stdout, &off.stderr) {
        return Output {
            status: 99,
            stdout: String::new(),
            stderr: format!(
                "outputs differ with --no-intrinsics\nstatus {} / {}\nstdout: {}\nstderr: {}",
                on.status,
                off.status,
                first_difference(&on.stdout, &off.stdout),
                first_difference(&on.stderr, &off.stderr)
            ),
        };
    }
    on
}

/// Every fixture of the eval stage passes, and its output is the same with
/// intrinsics and with every body interpreted.
#[test]
fn eval_fixtures_agree_without_intrinsics() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/eval");
    let mut fixtures: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "vhd"))
        .collect();
    fixtures.sort();
    let mut failures = String::new();
    // The guideline body of MATH_REAL departs from the declared definition
    // that the intrinsics follow on the arguments of this fixture alone
    // (LRM 16.6 b, G.1.2).
    let exempt = "intrinsic_math_real_definition.vhd";
    let checked: Vec<&std::path::PathBuf> = fixtures
        .iter()
        .filter(|p| p.file_name().is_none_or(|n| n != exempt))
        .collect();
    let results = pool::map(&checked, |p| p.display().to_string(), || (), |_, path| {
        let text = std::fs::read_to_string(path).unwrap();
        craft_lit::run("downto:eval", Tool::NativeInvocation(tool_both_ways), &text)
    });
    for (path, result) in checked.iter().zip(results) {
        if let Err(e) = result {
            writeln!(failures, "FAIL {}: {e}", path.display()).unwrap();
        }
    }
    assert!(failures.is_empty(), "{failures}");
    assert!(fixtures.len() > 20, "{}", fixtures.len());
}

/// Every corpus design and the bundled libraries evaluate to the same
/// declarations and diagnostics both ways, and intrinsics lower fewer
/// bodies.
#[test]
fn corpus_agrees_without_intrinsics() {
    let mut failures = Vec::new();
    let (mut on_total, mut off_total) = (Work::default(), Work::default());
    let all = designs();
    let results = pool::map(&all, |d| d.name.clone(), || (), |_, design| {
        let files: Vec<(String, String, String)> = design
            .files
            .iter()
            .map(|f| (f.path.clone(), f.library.clone(), f.text.clone()))
            .collect();
        both(&files, false)
    });
    for (design, result) in all.iter().zip(results) {
        match result {
            Ok((_, on, off)) => {
                on_total.lowered += on.lowered;
                on_total.parsed += on.parsed;
                off_total.lowered += off.lowered;
                off_total.parsed += off.parsed;
            }
            Err(e) => failures.push(format!("{}: {e}", design.name)),
        }
    }
    if let Err(e) = both(&[], true) {
        failures.push(format!("bundled libraries: {e}"));
    }
    println!("with intrinsics {on_total:?}, without {off_total:?}");
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(
        on_total.lowered < off_total.lowered,
        "{on_total:?} {off_total:?}"
    );
    assert!(
        on_total.parsed < off_total.parsed,
        "{on_total:?} {off_total:?}"
    );
}

/// A deterministic generator of test inputs.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Generated operands and calls, as the declarations of one package.
struct Gen {
    rng: Lcg,
    decls: String,
    n: usize,
    /// The length of the vector made last.
    last_len: usize,
}

const STD: &[char] = &['U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-'];

impl Gen {
    fn new(seed: u64) -> Self {
        Self {
            rng: Lcg(seed),
            decls: String::new(),
            n: 0,
            last_len: 0,
        }
    }

    fn name(&mut self, prefix: &str) -> String {
        self.n += 1;
        format!("{prefix}{}", self.n)
    }

    /// A constant of the array type `ty` with elements from `alphabet`,
    /// mostly '0' and '1', of length 0 to `max`, with random bounds and
    /// direction.
    fn vector(&mut self, ty: &str, alphabet: &[char], max: usize) -> String {
        let len = self.rng.below(max + 1);
        self.last_len = len;
        let low = self.rng.below(5);
        let range = if self.rng.below(2) == 0 {
            if len == 0 {
                format!("{} to {}", low + 1, low)
            } else {
                format!("{low} to {}", low + len - 1)
            }
        } else if len == 0 {
            format!("{low} downto {}", low + 1)
        } else {
            format!("{} downto {low}", low + len - 1)
        };
        let lit: String = (0..len)
            .map(|_| {
                if alphabet.len() > 2 && self.rng.below(4) == 0 {
                    *self.rng.pick(alphabet)
                } else {
                    *self.rng.pick(&['0', '1'])
                }
            })
            .collect();
        let name = self.name("o");
        writeln!(
            self.decls,
            "  constant {name} : {ty}({range}) := \"{lit}\";"
        )
        .unwrap();
        name
    }

    fn call(&mut self, ty: &str, expr: String) {
        let name = self.name("r");
        writeln!(self.decls, "  constant {name} : {ty} := {expr};").unwrap();
    }

    fn package(&self, name: &str, uses: &str) -> String {
        format!("{uses}\npackage {name} is\n{}end package;\n", self.decls)
    }
}

/// Integers that exercise sizes, signs and the ends of INTEGER.
const INTS: &[i64] = &[
    -2_147_483_648,
    -2_147_483_647,
    -129,
    -128,
    -9,
    -8,
    -5,
    -2,
    -1,
    0,
    1,
    2,
    3,
    7,
    8,
    9,
    127,
    128,
    255,
    256,
    1_000_000,
    2_147_483_647,
];

fn int(rng: &mut Lcg, natural: bool) -> String {
    loop {
        let v = *rng.pick(INTS);
        if natural && v < 0 {
            continue;
        }
        return if v == -2_147_483_648 {
            "integer'low".to_owned()
        } else if v < 0 {
            format!("({v})")
        } else {
            v.to_string()
        };
    }
}

/// STD_LOGIC_1164: every scalar operand pair for the binary operators,
/// and random vectors of every length up to five for the rest.
fn logic_package() -> String {
    let mut g = Gen::new(1);
    let ops = ["and", "nand", "or", "nor", "xor", "xnor"];
    for op in ops {
        for a in STD {
            for b in STD {
                g.call("std_ulogic", format!("'{a}' {op} '{b}'"));
            }
        }
    }
    for c in STD {
        let c = format!("std_ulogic'('{c}')");
        g.call("std_ulogic", format!("not {c}"));
        g.call("bit", format!("to_bit({c})"));
        g.call("bit", format!("to_bit({c}, '1')"));
        g.call("std_ulogic", format!("to_x01({c})"));
        g.call("std_ulogic", format!("to_x01z({c})"));
        g.call("std_ulogic", format!("to_ux01({c})"));
        g.call("std_ulogic", format!("to_01({c})"));
        g.call("std_ulogic", format!("to_01({c}, 'X')"));
        g.call("boolean", format!("\"??\"({c})"));
        g.call("boolean", format!("is_x({c})"));
    }
    for b in ['0', '1'] {
        g.call("std_ulogic", format!("to_stdulogic('{b}')"));
        g.call("std_ulogic", format!("to_x01(bit'('{b}'))"));
        g.call("std_ulogic", format!("to_x01z(bit'('{b}'))"));
        g.call("std_ulogic", format!("to_ux01(bit'('{b}'))"));
        g.call("std_ulogic", format!("to_01(bit'('{b}'))"));
    }
    for _ in 0..60 {
        let a = g.vector("std_ulogic_vector", STD, 5);
        let la = g.last_len;
        let s = *g.rng.pick(STD);
        let op = *g.rng.pick(&ops);
        g.call("std_ulogic_vector", format!("{a} {op} {a}"));
        g.call("std_ulogic_vector", format!("{a} {op} '{s}'"));
        g.call("std_ulogic_vector", format!("'{s}' {op} {a}"));
        g.call("std_ulogic", format!("{op} {a}"));
        g.call("std_ulogic_vector", format!("not {a}"));
        for sh in ["sll", "srl", "rol", "ror"] {
            let k = *g.rng.pick(&[-7i64, -3, -1, 0, 1, 2, 3, 5, 9]);
            // A rotation of a null vector divides by zero in the body.
            if la == 0 && sh.starts_with('r') {
                continue;
            }
            g.call("std_ulogic_vector", format!("{a} {sh} ({k})"));
        }
        g.call("bit_vector", format!("to_bitvector({a})"));
        g.call("bit_vector", format!("to_bitvector({a}, '1')"));
        g.call("std_ulogic_vector", format!("to_x01({a})"));
        g.call("std_ulogic_vector", format!("to_x01z({a})"));
        g.call("std_ulogic_vector", format!("to_ux01({a})"));
        g.call("std_ulogic_vector", format!("to_01({a})"));
        g.call("std_ulogic_vector", format!("to_01({a}, 'H')"));
        g.call("boolean", format!("is_x({a})"));
        g.call("std_logic_vector", format!("to_stdlogicvector({a})"));
        g.call("std_ulogic_vector", format!("to_stdulogicvector({a})"));
        let b = g.vector("bit_vector", &['0', '1'], 5);
        g.call("std_logic_vector", format!("to_stdlogicvector({b})"));
        g.call("std_ulogic_vector", format!("to_stdulogicvector({b})"));
        g.call("std_ulogic_vector", format!("to_x01({b})"));
        g.call("std_ulogic_vector", format!("to_x01z({b})"));
        g.call("std_ulogic_vector", format!("to_ux01({b})"));
        g.call("std_ulogic_vector", format!("to_01({b})"));
    }
    g.package("g_logic", "library ieee;\nuse ieee.std_logic_1164.all;")
}

/// One numeric package: `vec` names its UNSIGNED type and `svec` its
/// SIGNED type, if it has one; `call` how to call an operator of it; `to`
/// the names of its conversions to a vector.
struct NumPkg<'a> {
    name: &'a str,
    uses: &'a str,
    alphabet: &'a [char],
    vec: &'a str,
    svec: Option<&'a str>,
    qualify: Option<&'a str>,
    to_vec: &'a [&'a str],
}

fn numeric_package(p: &NumPkg<'_>, seed: u64) -> String {
    let mut g = Gen::new(seed);
    let op = |o: &str, a: &str, b: &str| match p.qualify {
        Some(q) => format!("{q}.\"{o}\"({a}, {b})"),
        None => format!("{a} {o} {b}"),
    };
    let elem = if p.alphabet.len() > 2 {
        STD
    } else {
        &['0', '1'][..]
    };
    let mut types = vec![(p.vec, false)];
    if let Some(s) = p.svec {
        types.push((s, true));
    }
    for (ty, signed) in types {
        let int = |rng: &mut Lcg| self::int(rng, !signed);
        for _ in 0..40 {
            let a = g.vector(ty, p.alphabet, 6);
            let la = g.last_len;
            let b = g.vector(ty, p.alphabet, 6);
            let lb = g.last_len;
            let i = int(&mut g.rng);
            let e = *g.rng.pick(elem);
            for o in ["+", "-", "*"] {
                g.call(ty, op(o, &a, &b));
                g.call(ty, op(o, &a, &i));
                g.call(ty, op(o, &i, &b));
            }
            // With a null vector, the body indexes it and fails: the
            // calls that fail are generated apart.
            for o in ["+", "-"] {
                if la > 0 {
                    g.call(ty, op(o, &a, &format!("'{e}'")));
                }
                if lb > 0 {
                    g.call(ty, op(o, &format!("'{e}'"), &b));
                }
            }
            for o in ["<", "<=", ">", ">=", "=", "/="] {
                g.call("boolean", op(o, &a, &b));
                g.call("boolean", op(o, &a, &i));
                g.call("boolean", op(o, &i, &b));
            }
            if signed {
                g.call(ty, format!("abs {a}"));
                g.call(ty, format!("- {a}"));
            }
            g.call(
                if signed { "integer" } else { "natural" },
                format!("to_integer({a})"),
            );
            let size = g.rng.below(10);
            for f in p.to_vec {
                if (*f == "to_signed") == signed {
                    g.call(ty, format!("{f}({i}, {size})"));
                    g.call(ty, format!("{f}({i}, {b})"));
                }
            }
            g.call(ty, format!("resize({a}, {size})"));
            g.call(ty, format!("resize({a}, {b})"));
            let k = g.rng.below(9);
            for f in ["shift_left", "shift_right", "rotate_left", "rotate_right"] {
                g.call(ty, format!("{f}({a}, {k})"));
            }
            let k = *g.rng.pick(&[-9i64, -4, -1, 0, 1, 2, 5, 8]);
            let shifts: &[&str] = if p.qualify.is_some() && !p.name.contains("bit") {
                &["sla", "sra"]
            } else {
                &["sll", "srl", "rol", "ror", "sla", "sra"]
            };
            for sh in shifts {
                g.call(ty, op(sh, &a, &format!("({k})")));
            }
        }
    }
    g.package(p.name, p.uses)
}

fn real_package() -> String {
    let mut g = Gen::new(7);
    let xs = [
        "0.0",
        "0.5",
        "-0.5",
        "1.5",
        "-1.5",
        "2.5",
        "-2.5",
        "0.49999999999999994",
        "-0.49999999999999994",
        "3.7",
        "-3.7",
        "1.0e-300",
        "-1.0e-300",
        "2147483646.5",
        "-2147483646.5",
        "2147483647.0",
        "-2147483647.0",
        "2147483647.5",
        "4503599627370495.5",
        "-4503599627370497.0",
        "1.0e300",
        "-1.0e300",
    ];
    // Where the guideline body of ROUND, CEIL or FLOOR departs from the
    // declared definition, which the intrinsic follows (LRM 16.6 b, G.1.2),
    // the two are not compared: eval/intrinsic_math_real_definition.vhd
    // tests those arguments against the definition.
    let departs = |f: &str, x: &str| {
        let v: f64 = x.parse().unwrap();
        (v.abs() >= 2_147_483_647.0 && v.fract() != 0.0)
            || (f == "round" && (v.abs() >= 2_147_483_646.5 || (0.4..0.5).contains(&v.abs())))
    };
    for x in xs {
        for f in ["sign", "ceil", "floor", "round", "trunc"] {
            if !departs(f, x) {
                g.call("real", format!("{f}({x})"));
            }
        }
        for y in xs {
            // A quotient beyond the range of REAL fails in the body: such
            // calls are generated apart.
            let (fx, fy): (f64, f64) = (x.parse().unwrap(), y.parse().unwrap());
            if fy != 0.0 && (fx / fy).abs() < 1.0e15 {
                g.call("real", format!("\"mod\"({x}, {y})"));
            }
            g.call("real", format!("realmax({x}, {y})"));
            g.call("real", format!("realmin({x}, {y})"));
        }
    }
    g.package("g_real", "library ieee;\nuse ieee.math_real.all;")
}

fn generated() -> Vec<(String, String, String)> {
    let std_alpha: &[char] = STD;
    let bit_alpha: &[char] = &['0', '1'];
    let pkgs = [
        NumPkg {
            name: "g_std",
            uses: "library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;",
            alphabet: std_alpha,
            vec: "unsigned",
            svec: Some("signed"),
            qualify: None,
            to_vec: &["to_unsigned", "to_signed"],
        },
        NumPkg {
            name: "g_bit",
            uses: "library ieee;\nuse ieee.numeric_bit.all;",
            alphabet: bit_alpha,
            vec: "unsigned",
            svec: Some("signed"),
            qualify: None,
            to_vec: &["to_unsigned", "to_signed"],
        },
        NumPkg {
            name: "g_std_unsigned",
            uses: "library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std_unsigned.all;",
            alphabet: std_alpha,
            vec: "std_ulogic_vector",
            svec: None,
            qualify: Some("ieee.numeric_std_unsigned"),
            to_vec: &["to_stdulogicvector", "to_stdlogicvector"],
        },
        NumPkg {
            name: "g_bit_unsigned",
            uses: "library ieee;\nuse ieee.numeric_bit_unsigned.all;",
            alphabet: bit_alpha,
            vec: "bit_vector",
            svec: None,
            qualify: Some("ieee.numeric_bit_unsigned"),
            to_vec: &["to_bitvector"],
        },
    ];
    let mut files = vec![("g_logic.vhd".to_owned(), "work".to_owned(), logic_package())];
    for (i, p) in pkgs.iter().enumerate() {
        files.push((
            format!("{}.vhd", p.name),
            "work".to_owned(),
            numeric_package(p, 11 + i as u64),
        ));
    }
    files.push(("g_real.vhd".to_owned(), "work".to_owned(), real_package()));
    files
}

/// Generated calls of every function with an intrinsic give the same
/// declarations both ways, every one of them is evaluated, and with
/// intrinsics no package body is lowered.
#[test]
fn generated_calls_agree_without_intrinsics() {
    let files = generated();
    let (text, on, off) = both(&files, false).unwrap_or_else(|e| panic!("{e}"));
    println!("with intrinsics {on:?}, without {off:?}");
    let calls = text
        .lines()
        .filter(|l| l.contains("constant work.g_") && l.contains(".r"))
        .count();
    let unevaluated: Vec<&str> = text
        .lines()
        .filter(|l| l.contains(": error") || l.contains(": deferred") || l.contains("Diagnostic"))
        .rev()
        .take(20)
        .collect();
    assert!(unevaluated.is_empty(), "{unevaluated:#?}");
    assert!(calls > 4000, "{calls}");
    // No package body is lowered, nor parsed: without intrinsics the
    // bodies of STD_LOGIC_1164, NUMERIC_STD, NUMERIC_BIT, their two
    // unsigned variants and MATH_REAL are parsed besides.
    assert_eq!(on.lowered, 0, "bodies lowered with intrinsics");
    assert!(off.lowered > 0);
    assert_eq!(off.parsed - on.parsed, 6, "{on:?} {off:?}");
}

/// Calls on which a body fails or reports an assertion of severity ERROR or
/// FAILURE: the intrinsic declines each, so the body reports it, the same
/// way both ways.
const FAILING: &str = "library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package g_help is
  function bad(n : integer) return integer;
  function deep(n : natural) return natural;
  function big return natural;
end package;
package body g_help is
  function bad(n : integer) return integer is
  begin
    assert n > 0 report \"not positive\" severity failure;
    return n;
  end function;
  function deep(n : natural) return natural is
  begin
    if n = 0 then
      return to_integer(unsigned'(\"1010\"));
    end if;
    return deep(n - 1);
  end function;
  function big return natural is
    constant a : unsigned(2**23 downto 0) := (others => '0');
  begin
    return to_integer(a + a);
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use work.g_help.all;
package g_fail is
  constant v4 : std_ulogic_vector(3 downto 0) := \"0101\";
  constant v2 : std_ulogic_vector(1 to 2) := \"01\";
  constant vn : std_ulogic_vector(1 to 0) := \"\";
  constant un : unsigned(1 to 0) := \"\";
  constant sn : signed(1 to 0) := \"\";
  constant u40 : unsigned(39 downto 0) := (39 => '1', others => '0');
  constant s40 : signed(39 downto 0) := (35 => '1', others => '0');
  constant s40n : signed(39 downto 0) := (39 => '1', others => '0');
  constant u4 : unsigned(3 downto 0) := \"1010\";
  constant f1 : std_ulogic_vector := v4 and v2;
  constant f2 : std_ulogic_vector := v4 xnor v2;
  constant f3 : unsigned := un + 'U';
  constant f4 : signed := '1' - sn;
  constant f5 : unsigned := to_unsigned(-1, 4);
  constant f6 : natural := to_integer(u40);
  constant f7 : integer := to_integer(s40);
  constant f8 : integer := to_integer(s40n);
  constant f9 : std_ulogic_vector := v4 sll integer'low;
  constant f10 : unsigned := u4 srl integer'low;
  constant f11 : std_ulogic_vector := vn rol 1;
  constant f12 : std_ulogic_vector := v4 ror integer'high;
  constant f13 : real := \"mod\"(1.0, 0.0);
  constant f14 : real := \"mod\"(1.0e300, 1.0e-300);
  constant f15 : unsigned := resize(u4, -1);
  constant f16 : signed := to_signed(5, -2);
  -- A failure in an actual is reported at the call, naming its callee.
  constant f17 : unsigned := to_unsigned(bad(0), 4);
  -- At the limit on nested calls the body reports it.
  constant f18 : natural := deep(999);
  -- A result beyond the limit on array elements is the body's to report.
  constant f19 : unsigned := to_unsigned(0, 2**24 + 1);
  constant f20 : natural := big;
end package;
";

#[test]
fn failing_calls_agree_without_intrinsics() {
    let files = vec![(
        "g_fail.vhd".to_owned(),
        "work".to_owned(),
        FAILING.to_owned(),
    )];
    let (text, _, _) = both(&files, false).unwrap_or_else(|e| panic!("{e}"));
    let failed = text
        .lines()
        .filter(|l| l.contains("constant work.g_fail.f") && l.ends_with(": error"))
        .count();
    let diagnostics = text.lines().filter(|l| l.contains("Diagnostic")).count();
    println!("{text}");
    assert!(failed >= 15, "{failed}");
    assert!(diagnostics >= 19, "{diagnostics}");
    for said in [
        "not positive\\\", in the call of to_unsigned",
        "more than 1000 nested calls, in the call of deep",
        "array elements would be created, in the call of to_unsigned",
        "array elements would be created, in the call of big",
    ] {
        assert!(text.contains(said), "{said}");
    }
}

/// A call in a function body is answered by the intrinsic: only the body
/// of the user's function is lowered.
#[test]
fn calls_in_bodies_agree_without_intrinsics() {
    let text = "library ieee;
use ieee.numeric_std.all;
package g_body is
  function sum(a, b : unsigned) return unsigned;
end package;
package body g_body is
  function sum(a, b : unsigned) return unsigned is
  begin
    return a + b;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.g_body.all;
package g_use is
  constant c : unsigned := sum(unsigned'(\"0110\"), unsigned'(\"0111\"));
end package;
";
    let files = vec![("g_body.vhd".to_owned(), "work".to_owned(), text.to_owned())];
    let (text, on, off) = both(&files, false).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.contains("constant work.g_use.c = \"1101\" (3 downto 0)"),
        "{text}"
    );
    assert_eq!(on.lowered, 1, "{on:?} {off:?}");
    assert!(off.lowered > 1, "{on:?} {off:?}");
}

/// Work on array operands is charged to the step limit, in proportion to
/// their lengths and before the work is done: a loop that compares two
/// vectors of 1,000,000 elements 2,000 times stops at the limit on steps
/// after a few iterations, whether the comparison is a call answered by an
/// intrinsic, a call of the package body, or the predefined operator of
/// BIT_VECTOR (LRM 9.2.3). A product of two vectors of 4,000 elements is
/// charged the product of their lengths, and two conversions to vectors
/// of 2**23 elements the length of each result, so both pass the limit
/// on steps before either is computed. A reduction of a BIT_VECTOR is
/// charged its length too, but no step is counted for a
/// comparison outside any call.
#[test]
fn array_work_is_charged_to_steps() {
    let text = "library ieee;
use ieee.numeric_std.all;
package g_spin is
  function spin(v : unsigned; n : natural) return natural;
  function spin_bits(v : bit_vector; n : natural) return natural;
  function spin_xor(v : bit_vector; n : natural) return natural;
  function square(v : unsigned) return natural;
  function twice return natural;
end package;
package body g_spin is
  function spin(v : unsigned; n : natural) return natural is
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if v < v then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
  function spin_bits(v : bit_vector; n : natural) return natural is
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if v < v then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
  function spin_xor(v : bit_vector; n : natural) return natural is
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if (xor v) = '1' then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
  function square(v : unsigned) return natural is
    constant p : unsigned := v * v;
  begin
    return p'length;
  end function;
  function twice return natural is
    constant a : unsigned := to_unsigned(0, 2**23);
    constant b : unsigned := to_unsigned(0, 2**23);
  begin
    return a'length + b'length;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.g_spin.all;
package g_use is
  constant big : unsigned(999999 downto 0) := (others => '1');
  constant bits : bit_vector(999999 downto 0) := (others => '1');
  constant r : natural := spin(big, 2000);
  constant r_bits : natural := spin_bits(bits, 2000);
  constant wide : unsigned(3999 downto 0) := (others => '1');
  constant r_square : natural := square(wide);
  constant r_twice : natural := twice;
  constant r_xor : natural := spin_xor(bits, 100);
  -- Outside a call no step is counted.
  constant huge : bit_vector(5999999 downto 0) := (others => '1');
  constant r_top : boolean := huge < huge;
end package;
";
    let files = vec![("g_spin.vhd".to_owned(), "work".to_owned(), text.to_owned())];
    for mode in [Intrinsics::On, Intrinsics::Off] {
        let (text, _) = evaluate(&files, false, mode);
        for c in ["r", "r_bits", "r_square", "r_twice", "r_xor"] {
            let line = format!("constant work.g_use.{c} : deferred (limit)");
            assert!(text.contains(&line), "{mode:?}: {line}\n{text}");
        }
        let stops = text
            .lines()
            .filter(|l| l.contains("DT0408") && l.contains("evaluation stopped"))
            .count();
        assert_eq!(stops, 5, "{mode:?}\n{text}");
        assert!(text.contains("constant work.g_use.r_top = false"), "{text}");
    }
}

/// Copies are charged to the step limit per scalar element before they
/// are made: assigning a vector of 1,000,000 elements, a slice of it, a
/// conversion of it, and comparing records or arrays of arrays that hold
/// 1,000,000 scalars, 2,000 times each, stop at the limit on steps after a
/// few iterations (LRM 9.2.3, 9.3.6, 10.6.2.1). The same loops over 8
/// elements finish.
#[test]
fn copies_and_composite_equality_are_charged_to_steps() {
    let body = |n: usize| {
        let hi = n - 1;
        let half = n / 2;
        let rows = (n as f64).sqrt() as usize;
        format!(
            "package g_copy is
  type bits is array (natural range <>) of bit;
  type rec is record
    a : bit_vector({hi} downto 0);
  end record;
  type mat is array (0 to {r}) of bit_vector({r} downto 0);
  function copies(n : natural) return natural;
  function slices(n : natural) return natural;
  function converts(n : natural) return natural;
  function records(n : natural) return natural;
  function nested(n : natural) return natural;
end package;
package body g_copy is
  function copies(n : natural) return natural is
    variable v, w : bit_vector({hi} downto 0);
  begin
    for i in 1 to n loop
      w := v;
    end loop;
    return w'length;
  end function;
  function slices(n : natural) return natural is
    variable v : bit_vector({hi} downto 0);
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if v({hi} downto {half})({hi}) = '0' then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
  function converts(n : natural) return natural is
    variable b : bits({hi} downto 0);
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if bit_vector(b)(0) = '0' then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
  function records(n : natural) return natural is
    variable x : rec;
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if x = x then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
  function nested(n : natural) return natural is
    variable m : mat;
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      if m = m then
        c := c + 1;
      end if;
    end loop;
    return c;
  end function;
end package body;
use work.g_copy.all;
package g_use is
  constant r_copies : natural := copies(2000);
  constant r_slices : natural := slices(2000);
  constant r_converts : natural := converts(2000);
  constant r_records : natural := records(2000);
  constant r_nested : natural := nested(2000);
end package;
",
            r = rows - 1
        )
    };
    let names = [
        "r_copies",
        "r_slices",
        "r_converts",
        "r_records",
        "r_nested",
    ];
    let big = vec![("g_copy.vhd".to_owned(), "work".to_owned(), body(1_000_000))];
    let (text, _) = evaluate(&big, false, Intrinsics::On);
    for c in names {
        let line = format!("constant work.g_use.{c} : deferred (limit)");
        assert!(text.contains(&line), "{line}\n{text}");
    }
    let small = vec![("g_copy.vhd".to_owned(), "work".to_owned(), body(16))];
    let (text, _) = evaluate(&small, false, Intrinsics::On);
    for (c, v) in names.iter().zip([16, 2000, 2000, 2000, 2000]) {
        let line = format!("constant work.g_use.{c} = {v}");
        assert!(text.contains(&line), "{line}\n{text}");
    }
}

/// An intrinsic that declines gives back what it charged, so the body
/// that answers instead runs from the same count of steps: shifting a
/// STD_ULOGIC_VECTOR of 2 elements by 2,147,483,645, which the intrinsic
/// leaves to the body, 900,000 times gives the value both ways, within
/// the limit on steps: without the refund the intrinsic run would reach
/// the limit.
#[test]
fn a_declined_intrinsic_gives_back_its_charge() {
    let text = "library ieee;
use ieee.std_logic_1164.all;
package g_shift is
  function spin(n : natural) return std_ulogic_vector;
end package;
package body g_shift is
  function spin(n : natural) return std_ulogic_vector is
    variable v : std_ulogic_vector(1 downto 0) := \"11\";
    variable w : std_ulogic_vector(1 downto 0);
  begin
    for i in 1 to n loop
      w := v sll 2147483645;
    end loop;
    return w;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.g_shift.all;
package g_use is
  constant r : std_ulogic_vector(1 downto 0) := spin(900000);
end package;
";
    let files = vec![("g_shift.vhd".to_owned(), "work".to_owned(), text.to_owned())];
    let (text, _, _) = both(&files, false).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.contains("constant work.g_use.r = \"00\" (1 downto 0)"),
        "{text}"
    );
}

/// The TEXTIO, ENV and string conversion operations of the evaluator over
/// extreme arguments: FIELD and DIGITS of 0, 1, 65535, 65536, 2**24 and
/// NATURAL'HIGH, the extreme and special REAL values, TIME extremes with
/// each UNIT, values of 0 to 65536 elements, and lines that hold numbers
/// past the range of their type. Nothing panics, the results are the same
/// with intrinsics and with bodies only, and a fixed form with more digits
/// than formatting can give in one step is exact.
#[test]
fn native_operations_survive_extreme_arguments() {
    let sizes = ["0", "1", "65535", "65536", "2**24", "natural'high"];
    let reals = [
        "0.0",
        "-0.0",
        "0.5",
        "-0.001",
        "real'high",
        "real'low",
        "1.0e-308",
        "4.9406564584124654e-324",
        "-1.0e308",
        "123.456",
    ];
    let times = ["time'high", "time'low", "0 fs", "1 fs", "-1 fs", "1 hr"];
    let units = ["fs", "ps", "ns", "us", "ms", "sec", "min", "hr"];
    let vectors = [
        "(1 to 0 => '1')",
        "(1 to 1 => '1')",
        "(1 to 65535 => '1')",
        "(1 to 65536 => '1')",
    ];
    let mut writes = Vec::new();
    let mut exprs = Vec::new();
    for f in sizes {
        for w in [
            "'a'".to_owned(),
            "string'(\"ab\")".to_owned(),
            "integer'low".to_owned(),
            "integer'high".to_owned(),
            "true".to_owned(),
            "bit'('1')".to_owned(),
            "bit_vector'(\"101\")".to_owned(),
        ] {
            writes.push(format!("write(l, {w}, right, {f});"));
            writes.push(format!("write(l, {w}, left, {f});"));
        }
        writes.push(format!("write(l, real'high, right, {f}, 0);"));
        writes.push(format!("write(l, time'high, left, {f}, ns);"));
        writes.push(format!("hwrite(l, x\"ff\", right, {f});"));
        writes.push(format!("owrite(l, o\"7\", left, {f});"));
        exprs.push(format!("justify(\"ab\", right, {f})"));
        exprs.push(format!("justify(\"\", left, {f})"));
        for x in reals {
            writes.push(format!("write(l, {x}, right, 0, {f});"));
            exprs.push(format!("to_string({x}, {f})"));
        }
    }
    for x in reals {
        writes.push(format!("write(l, {x});"));
        exprs.push(format!("to_string({x})"));
    }
    for t in times {
        for u in units {
            writes.push(format!("write(l, {t}, right, 0, {u});"));
            exprs.push(format!("to_string({t}, {u})"));
        }
        writes.push(format!("write(l, {t}, right, 0, 2 ns);"));
    }
    for v in vectors {
        for c in ["to_string", "to_bstring", "to_ostring", "to_hstring"] {
            exprs.push(format!("{c}(bit_vector'{v})"));
        }
        writes.push(format!("write(l, bit_vector'{v});"));
        writes.push(format!("hwrite(l, bit_vector'{v});"));
        writes.push(format!("owrite(l, bit_vector'{v});"));
    }
    exprs.push("time'image(resolution_limit)".to_owned());
    let contents = [
        "\"\"",
        "\" \"",
        "\"2147483648\"",
        "\"-2147483649\"",
        "\"2147483647\"",
        "\"1e400\"",
        "\"1.0e-400\"",
        "\"1.0e999999999999999999\"",
        "\"9223372036854775807 hr\"",
        "\"-9223372036854775808 fs\"",
        "\"99999999999999999999 ns\"",
        "\"ffffffffffffffffffffff\"",
        "\"77777777777777777777777\"",
        "\"16#FF#\"",
        "\"true\"",
        "(1 to 65536 => '1')",
    ];
    let targets = [
        ("integer", "0"),
        ("real", "0.0"),
        ("time", "0 fs"),
        ("boolean", "false"),
        ("bit", "'0'"),
        ("character", "nul"),
        ("string(1 to 0)", "\"\""),
        ("string(1 to 3)", "\"xyz\""),
        ("string(1 to 65536)", "(others => 'x')"),
        ("bit_vector(1 to 0)", "\"\""),
        ("bit_vector(1 to 1)", "\"0\""),
        ("bit_vector(1 to 64)", "(others => '0')"),
    ];
    let mut reads = Vec::new();
    for c in contents {
        for (t, init) in targets {
            reads.push((c, t, init, "read(l, v, ok);"));
        }
        for (t, init) in &targets[9..] {
            reads.push((c, t, init, "hread(l, v, ok);"));
            reads.push((c, t, init, "oread(l, v, ok);"));
        }
        for (t, init) in &targets[6..9] {
            reads.push((c, t, init, "sread(l, v, n);"));
        }
    }
    let mut body = String::new();
    let mut decls = String::new();
    let mut uses = String::new();
    for (i, w) in writes.iter().enumerate() {
        writeln!(decls, "  impure function w{i} return natural;").unwrap();
        writeln!(
            body,
            "  impure function w{i} return natural is\n    variable l : line;\n  begin\n    {w}\n    return l'length;\n  end function;"
        )
        .unwrap();
        writeln!(uses, "  constant cw{i} : natural := w{i};").unwrap();
    }
    for (i, (c, t, init, op)) in reads.iter().enumerate() {
        writeln!(decls, "  impure function r{i} return natural;").unwrap();
        writeln!(
            body,
            "  impure function r{i} return natural is\n    variable l : line := new string'({c});\n    variable v : {t} := {init};\n    variable ok : boolean := true;\n    variable n : natural := 0;\n  begin\n    {op}\n    return boolean'pos(ok) * 1000000 + n * 1000 + l'length;\n  end function;"
        )
        .unwrap();
        writeln!(uses, "  constant cr{i} : natural := r{i};").unwrap();
    }
    for (i, x) in exprs.iter().enumerate() {
        writeln!(decls, "  impure function e{i} return natural;").unwrap();
        writeln!(
            body,
            "  impure function e{i} return natural is\n    constant s : string := {x};\n  begin\n    return s'length;\n  end function;"
        )
        .unwrap();
        writeln!(uses, "  constant ce{i} : natural := e{i};").unwrap();
    }
    // Files: an empty name and a long one, and a line of 65,536 characters
    // written and read back.
    decls.push_str("  impure function files(n : natural) return natural;\n");
    body.push_str(
        "  impure function files(n : natural) return natural is
    file f : text;
    variable st : file_open_status;
    variable l : line;
    variable s : natural := 0;
  begin
    file_open(st, f, string'(1 to n => 'f'), write_mode);
    if st = open_ok then
      write(l, string'(1 to 65536 => 'z'));
      writeline(f, l);
      file_close(f);
      file_open(st, f, string'(1 to n => 'f'), read_mode);
      readline(f, l);
      s := l'length;
      file_close(f);
    end if;
    return file_open_status'pos(st) * 1000000 + s;
  end function;
",
    );
    for n in ["0", "1", "65536"] {
        writeln!(uses, "  constant cf{n} : natural := files({n});").unwrap();
    }
    // The fixed form past the precision formatting gives in one step.
    uses.push_str(
        "  constant digits_long : boolean := to_string(0.5, 65536) = \"0.5\" & (1 to 65535 => '0');
  constant digits_tiny : string := to_string(4.9406564584124654e-324, 1080)(1070 to 1080);
",
    );
    let text = format!(
        "use std.textio.all;\nuse std.env.all;\npackage x is\n{decls}end package;\npackage body x is\n{body}end package body;\nuse std.textio.all;\nuse std.env.all;\nuse work.x.all;\npackage u is\n{uses}end package;\n"
    );
    let files = vec![("x.vhd".to_owned(), "work".to_owned(), text)];
    let (text, _, _) = both(&files, false).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.contains("constant work.u.digits_long = true"),
        "{text}"
    );
    // 2**-1074 is 5**1074 / 10**1074: its 1,074 digits after the point,
    // then zeros.
    let mut five = vec![1u8];
    for _ in 0..1074 {
        let mut carry = 0;
        for d in &mut five {
            let v = *d * 5 + carry;
            *d = v % 10;
            carry = v / 10;
        }
        if carry > 0 {
            five.push(carry);
        }
    }
    let frac: String = five.iter().rev().map(|d| char::from(b'0' + d)).collect();
    let full = format!("0.{frac:0>1074}000000");
    let tail = &full[1069..1080];
    assert!(
        text.contains(&format!("constant work.u.digits_tiny = \"{tail}\"")),
        "{tail}"
    );
}
