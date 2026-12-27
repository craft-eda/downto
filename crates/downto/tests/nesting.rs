//! Declarations nested as deep as a generator likes: types of types, and
//! package instances each declared in the package of the one before. No
//! nesting may exhaust the stack, whatever the size of the stack and of the
//! input (issue 300). An exhausted stack aborts the process, so each shape is
//! analysed in a process of its own.
use downto::api::{ElabRequest, Session};
use downto::base::{Severity, SourceId};
use std::fmt::Write as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The variable that tells a child process what to analyse.
const TASK: &str = "DOWNTO_NESTING_TASK";

/// The task that counts the instances followed, and analyses no shape.
const FOLLOWED: &str = "instances followed";

/// How long a child process may take, many times what the slowest does: work
/// that grows faster than the nesting has no end in it.
const LIMIT: Duration = Duration::from_secs(240);

/// The stack of the thread that analyses, in MiB. Code that is not optimised
/// needs several times as much.
const STACK: usize = if cfg!(debug_assertions) { 16 } else { 2 };

/// The levels of the declarations, and of the packages: the larger number is
/// several times what [`STACK`] holds where a stage recurses over them.
const LEVELS: [(usize, usize); 2] = if cfg!(debug_assertions) {
    [(750, 3_000), (300, 1_200)]
} else {
    [(5_000, 20_000), (1_000, 4_000)]
};

/// A chain of declarations in one package: the first, each next one, which
/// names the one before (`$j`), and what an architecture declares with the
/// last (`$l`).
type Chain = (&'static str, &'static str, &'static str, &'static str);

const CHAINS: &[Chain] = &[
    (
        "records",
        "type t0 is record e : integer; end record;",
        "type t$i is record e : t$j; end record;",
        "signal s : work.p.t$l;",
    ),
    (
        "arrays",
        "type t0 is array (0 to 0) of integer;",
        "type t$i is array (0 to 0) of t$j;",
        "signal s : work.p.t$l;",
    ),
    (
        "records of arrays",
        "type t0 is record e : integer; end record;",
        "type u$i is array (0 to 0) of t$j; type t$i is record e : u$i; end record;",
        "signal s : work.p.t$l;",
    ),
    (
        "records of subtypes",
        "type t0 is record e : integer; end record; subtype s0 is t0;",
        "type t$i is record e : s$j; end record; subtype s$i is t$i;",
        "signal s : work.p.s$l;",
    ),
    (
        "records of access types",
        "type t0 is record e : integer; end record; type q0 is access t0;",
        "type t$i is record e : q$j; end record; type q$i is access t$i;",
        "",
    ),
    (
        "access types",
        "type q0 is access integer;",
        "type q$i is access q$j;",
        "begin process variable v : work.p.q$l; begin v.all := null; wait; end process;",
    ),
    (
        "records and access types of a process",
        "type t0 is record e : integer; end record; type q0 is access t0;",
        "type t$i is record e : q$j; end record; type q$i is access t$i;",
        "begin process variable v : work.p.q$l; begin v.e := null; wait; end process;",
    ),
    (
        "subtypes",
        "subtype t0 is integer range 0 to 5;",
        "subtype t$i is t$j;",
        "signal s : work.p.t$l;",
    ),
    (
        "aliases",
        "constant c0 : integer := 3;",
        "alias c$i is c$j;",
        "constant s : integer := work.p.c$l;",
    ),
    (
        "constants",
        "constant c0 : integer := 3;",
        "constant c$i : integer := c$j + 1;",
        "constant s : integer := work.p.c$l;",
    ),
];

fn chain((_, first, step, last): &Chain, n: usize) -> String {
    let mut out = format!("package p is\n{first}\n");
    for i in 1..n {
        let step = step.replace("$i", &i.to_string());
        let _ = writeln!(out, "{}", step.replace("$j", &(i - 1).to_string()));
    }
    let last = last.replace("$l", &(n - 1).to_string());
    let begin = if last.starts_with("begin") { "" } else { "begin" };
    out + &format!(
        "end package;\nentity top is end entity;\narchitecture a of top is\n{last}\n{begin} end architecture;\n"
    )
}

/// Chains of library units, each written before the one it names (`$j`).
const UNITS: &[Chain] = &[
    (
        "records of other packages",
        "package p0 is type t is record e : integer; end record; end package;",
        "package p$i is type t is record e : work.p$j.t; end record; end package;",
        "signal s : work.p$l.t;",
    ),
    (
        "subtypes of other packages",
        "package p0 is subtype t is integer range 0 to 5; end package;",
        "package p$i is subtype t is work.p$j.t; end package;",
        "signal s : work.p$l.t;",
    ),
    (
        "aliases of other packages",
        "package p0 is constant c : integer := 3; end package;",
        "package p$i is alias c is work.p$j.c; end package;",
        "constant s : integer := work.p$l.c;",
    ),
    (
        "generic types of other instances",
        "package g is generic (type t); type r is record e : t; end record; end package;\npackage p0 is new work.g generic map (t => integer);",
        "package p$i is new work.g generic map (t => work.p$j.r);",
        "signal s : work.p$l.r;",
    ),
];

fn units((_, first, step, last): &Chain, n: usize) -> String {
    let mut out = String::new();
    for i in (1..n).rev() {
        let step = step.replace("$i", &i.to_string());
        let _ = writeln!(out, "{}", step.replace("$j", &(i - 1).to_string()));
    }
    let last = last.replace("$l", &(n - 1).to_string());
    out + &format!(
        "{first}\nentity top is end entity;\narchitecture a of top is\n{last}\nbegin end architecture;\n"
    )
}

/// A chain of generic packages, each of which declares an instance of the
/// next one.
#[derive(Clone, Copy)]
struct Packages {
    name: &'static str,
    /// The instance is in the body of the package, not in its declaration.
    body: bool,
    /// The generic constant of the instance.
    actual: &'static str,
    /// What the package declares, and what the last one does.
    member: (&'static str, &'static str),
    /// What the design entity declares.
    top: &'static str,
}

const VALUE: (&str, &str) = ("constant c : integer := k;", "constant c : integer := k;");
const SUM: (&str, &str) = ("constant c : integer := i.c + 1;", VALUE.1);
const RECORD: (&str, &str) = (
    "type t is record e : i.t; end record;",
    "type t is record e : integer range 0 to k; end record;",
);

const LIBRARY: &str = "constant s : integer := work.q.c;";
const LOCAL: &str = "package i is new work.p0 generic map (k => 0); constant s : integer := i.c;";
/// The instance waits for the generic of the design entity.
const WAITS: &str = "package i is new work.p0 generic map (k => g); constant s : integer := i.c;";

const PACKAGES: &[Packages] = &[
    Packages {
        name: THROUGH,
        body: false,
        actual: "k + 1",
        member: (
            "package h is generic (v : integer); constant c : integer := v + k; end package; \
             package j is new i.h generic map (v => 1); constant c : integer := j.c;",
            "package h is generic (v : integer); constant c : integer := v + k; end package; \
             constant c : integer := k;",
        ),
        top: WAITS,
    },
    Packages {
        name: BESIDE,
        body: false,
        actual: "k + 1",
        member: (
            "package h is generic (v : integer); constant c : integer := v + k; end package; \
             package g is generic (w : integer); package j is new i.h generic map (v => w); \
             constant c : integer := j.c; end package; \
             package q is new g generic map (w => 1); constant c : integer := q.c;",
            "package h is generic (v : integer); constant c : integer := v + k; end package; \
             constant c : integer := k;",
        ),
        top: WAITS,
    },
    Packages {
        name: "instances in bodies",
        body: true,
        actual: "k + 1",
        member: VALUE,
        top: LIBRARY,
    },
    Packages {
        name: "instances in bodies, of a block",
        body: true,
        actual: "1",
        member: VALUE,
        top: LOCAL,
    },
    Packages {
        name: "instances in bodies, waiting",
        body: true,
        actual: "k + 1",
        member: VALUE,
        top: WAITS,
    },
    Packages {
        name: "instances in packages",
        body: false,
        actual: "k + 1",
        member: VALUE,
        top: LIBRARY,
    },
    Packages {
        name: "instances read by the package around",
        body: false,
        actual: "1",
        member: SUM,
        top: LIBRARY,
    },
    Packages {
        name: "instances read by the package around, waiting",
        body: false,
        actual: "k + 1",
        member: SUM,
        top: WAITS,
    },
    Packages {
        name: "records of the instance in the package",
        body: false,
        actual: "k",
        member: RECORD,
        top: "signal s : work.q.t;",
    },
];

fn packages(p: &Packages, n: usize) -> String {
    let mut out = String::new();
    for i in 0..n {
        let last = i + 1 == n;
        let inner = match last {
            true => String::new(),
            false => format!(
                "package i is new work.p{} generic map (k => {});\n",
                i + 1,
                p.actual
            ),
        };
        let member = if last { p.member.1 } else { p.member.0 };
        let (before, after) = match p.body {
            true => (
                String::new(),
                format!("package body p{i} is\n{inner}end package body;\n"),
            ),
            false => (inner, String::new()),
        };
        let _ = write!(
            out,
            "package p{i} is\ngeneric (k : integer);\n{before}{member}\nend package;\n{after}"
        );
    }
    out + &format!(
        "package q is new work.p0 generic map (k => 0);\nentity top is generic (g : integer := 1); end entity;\narchitecture a of top is\n{}\nbegin end architecture;\n",
        p.top
    )
}

/// The source of the shape `name` with `n` levels.
fn source(name: &str, n: usize) -> String {
    if let Some(c) = UNITS.iter().find(|c| c.0 == name) {
        return units(c, n);
    }
    match CHAINS.iter().find(|c| c.0 == name) {
        Some(c) => chain(c, n),
        None => {
            let p = PACKAGES.iter().find(|p| p.name == name);
            packages(p.expect("a shape"), n)
        }
    }
}

fn session(text: String) -> Session {
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text);
    s
}

/// Analyse the shape with `n` levels in every stage, again after an edit of
/// the innermost level, and drop the session. Gives the work of the first
/// run.
fn analyse(name: &str, n: usize) -> usize {
    let text = source(name, n);
    let mut s = session(text.clone());
    s.count_steps();
    let run = |s: &Session| {
        s.eval(false);
        let root = ElabRequest::new("work", "top");
        let found = s.design(&root).expect("a root").diagnostics;
        for (_, d) in &found {
            assert_eq!(d.severity, Severity::Warning, "{name}: {d:?}");
            assert!(["DT0408", "DT0600"].contains(&d.code), "{name}: {d:?}");
        }
    };
    run(&s);
    let steps: usize = s.take_steps().values().sum();
    let runs: usize = s.take_executions().values().sum();
    let edited = text.replacen("integer", "natural", 1);
    s.set_file(SourceId(0), "t.vhd", "work", edited);
    run(&s);
    steps + runs
}

/// The shape whose instances are each named through the one before.
const THROUGH: &str = "instances of a package of the instance before";

/// The same, but each is in an instance beside the one it is named through.
const BESIDE: &str = "instances of a package of an instance beside the one around";

/// The instances that the evaluation of `n` levels of the shape `name` follows
/// outwards, with every level within the limit.
fn followed(name: &str, n: usize) -> usize {
    let mut s = session(source(name, n));
    s.set_max_nesting(n as u32 + 2);
    s.count_steps();
    s.eval(false);
    s.take_steps().get("instances around").copied().unwrap_or(0)
}

/// What a child process does; nothing in the process of the test run.
#[test]
fn child() {
    let Ok(name) = std::env::var(TASK) else {
        return;
    };
    std::thread::Builder::new()
        .stack_size(STACK << 20)
        .spawn(move || {
            if name == FOLLOWED {
                let (small, large) = LEVELS[1];
                for name in [THROUGH, BESIDE] {
                let (a, b) = (followed(name, small), followed(name, large));
                assert!(a >= small, "{name}: only {a} instances are counted");
                assert!(b <= a * 5, "{name}: {a} for {small} levels, {b} for {large}");
                }
                return;
            }
            let packages = !CHAINS.iter().any(|c| c.0 == name);
            let (small, large) = LEVELS[usize::from(packages)];
            let (a, b) = (analyse(&name, small), analyse(&name, large));
            assert!(a >= small, "{name}: only {a} units of work are counted");
            assert!(b <= a * 5, "{name}: {a} for {small} levels, {b} for {large}");
        })
        .expect("a thread")
        .join()
        .expect("no panic");
}

fn assert_ends(names: impl Iterator<Item = &'static str>) {
    let exe = std::env::current_exe().expect("the test binary");
    let mut failed = String::new();
    for name in names {
        let mut child = Command::new(&exe)
            .args(["nesting::child", "--exact", "--nocapture"])
            .env(TASK, name)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("a child process");
        let start = Instant::now();
        while child.try_wait().expect("a status").is_none() {
            if start.elapsed() > LIMIT {
                let _ = writeln!(failed, "{name}: no end in {LIMIT:?}");
                child.kill().expect("a child process to stop");
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let out = child.wait_with_output().expect("the output of the child");
        let text = String::from_utf8_lossy(&out.stdout);
        if !out.status.success() || !text.contains("1 passed") {
            let err = String::from_utf8_lossy(&out.stderr);
            let _ = writeln!(failed, "{name}: {}\n{err}", out.status);
        }
    }
    assert!(failed.is_empty(), "{failed}");
}

/// Types of types and other declarations that each name the one before end
/// in a result on a small stack, in work linear in their number.
#[test]
fn nested_declarations_end_on_a_small_stack() {
    assert_ends(CHAINS.iter().map(|c| c.0));
}

/// So do package instances, each declared in the package of the one before.
#[test]
fn nested_package_instances_end_on_a_small_stack() {
    assert_ends(PACKAGES.iter().map(|p| p.name));
}

/// Finding the instance that each one is seen through follows a number of
/// instances linear in the nesting, not all those around for each.
#[test]
fn nested_package_instances_follow_few_instances() {
    assert_ends(std::iter::once(FOLLOWED));
}

/// So do declarations of other library units, in any order of the units.
#[test]
fn declarations_through_many_units_end_on_a_small_stack() {
    assert_ends(UNITS.iter().map(|u| u.0));
}

/// The diagnostics of the design of `text` with a limit of `limit` levels,
/// or the default.
fn found(text: &str, limit: Option<u32>) -> Vec<(&'static str, String)> {
    let mut s = session(text.to_owned());
    if let Some(n) = limit {
        s.set_max_nesting(n);
    }
    let root = ElabRequest::new("work", "top");
    let report = s.design(&root).expect("a root");
    let all = report.diagnostics.iter();
    all.map(|(_, d)| (d.code, d.message.clone())).collect()
}

/// A type nested past the limit has no value, with one warning however many
/// types are past it; the host sets the limit.
#[test]
fn the_limit_on_nested_types_is_an_option() {
    for (name, scalars) in [("records", 0), ("arrays", 0), ("subtypes", 1)] {
        let codes = |n, limit| -> Vec<&str> {
            found(&source(name, n), limit).iter().map(|d| d.0).collect()
        };
        assert_eq!(codes(8, Some(8)), [""; 0], "{name}");
        let past = codes(12, Some(8));
        let limits = past.iter().filter(|c| **c == "DT0408").count();
        assert_eq!(limits, 1 - scalars, "{name}: {past:?}");
    }
    let text = source("records", 9);
    let past = found(&text, Some(8));
    assert!(past.iter().any(|d| d.1.contains("8")), "{past:?}");
    assert!(found(&text, None).is_empty());
}

/// Package instances that wait for the hierarchy are elaborated as deep as
/// the limit says, and the design lists them as deep.
#[test]
fn the_limit_on_nested_package_instances_is_an_option() {
    let text = source("instances in bodies, waiting", 9);
    assert!(found(&text, None).is_empty());
    assert!(found(&text, Some(9)).is_empty());
    let past = found(&text, Some(8));
    let limits: Vec<&str> = (past.iter().filter(|d| d.0 == "DT0408"))
        .map(|d| d.1.as_str())
        .collect();
    assert_eq!(limits.len(), 1, "{past:?}");
    assert!(limits[0].contains("nests more than 8 instances"), "{past:?}");
    let listed = past.iter().filter(|d| d.1.contains("package instance i and any as deep"));
    assert_eq!(listed.count(), 1, "{past:?}");
    // One that needs nothing of the hierarchy has every value.
    let text = source("instances in bodies, of a block", 9);
    let codes: Vec<&str> = found(&text, Some(8)).iter().map(|d| d.0).collect();
    assert_eq!(codes, ["DT0600"]);
}

/// A chain of `n` constants whose second names `bad` in `named`, and a package
/// instance that reads the last.
fn names_a_failure(bad: &str, named: &str, n: usize) -> String {
    let mut out = format!(
        "entity top is generic (g : integer := 2); end entity;
architecture a of top is
function fb(b : boolean) return integer is begin if b then return 1; end if; return 0; end function;
function warn(x : integer) return integer is begin assert x = 0 severity error; return x; end function;
constant bad : {bad};
constant c0 : integer := g;
constant c1 : integer := c0 + {named};
"
    );
    for i in 2..n {
        let _ = writeln!(out, "constant c{i} : integer := c{} + 1;", i - 1);
    }
    out + &format!(
        "package gp is generic (k : integer); constant z : integer := k + c{};
package inner is generic (m : integer); end package;
package ii is new inner generic map (z); end package;
package u is new gp generic map (k => 2);
begin end architecture;
",
        n - 1
    )
}

/// A chain long enough for its declarations to be evaluated ahead reports
/// what a short one does, whose declarations are evaluated where they are
/// read: a failure once, and not again for one that is only named.
#[test]
fn a_failure_that_a_chain_only_names_is_reported_once() {
    let bad = [
        ("integer := warn(5)", ["fb(g = 0 and bad = 1)", "fb(bad = 1)"]),
        ("integer range 0 to 3 := 5", ["fb(false and bad = 1)", "fb(bad = 1)"]),
        ("bit_vector(0 to 1) := \"000\"", ["bad'length", "fb(bad = \"01\")"]),
    ];
    for (bad, named) in bad {
        for (read, named) in [(false, named[0]), (true, named[1])] {
            let of = |n| -> Vec<(&'static str, String)> {
                let all = found(&names_a_failure(bad, named, n), None);
                all.into_iter().filter(|d| d.0 != "DT0600").collect()
            };
            let short = of(4);
            assert!(read || short.len() == 1, "{bad} {named}: {short:?}");
            for n in [8, 9, 10, 12, 40] {
                assert_eq!(of(n), short, "{bad} {named} {n}");
            }
        }
    }
}

/// With one unit of work fewer than its elaboration takes, each shape ends
/// with the error of the limit, and with few units too.
#[test]
fn each_shape_ends_at_the_limit_on_work() {
    let names = UNITS.iter().chain(CHAINS).map(|c| c.0);
    for name in names.chain(PACKAGES.iter().map(|p| p.name)) {
        let mut s = session(source(name, 100));
        let root = ElabRequest::new("work", "top");
        let work = s.elab(&root).expect("a root").metrics.work;
        for most in [0, work / 2, work - 1] {
            s.set_max_work(Some(most));
            let found = s.design(&root).expect("a root").diagnostics;
            let errors = found.iter().filter(|(_, d)| d.severity == Severity::Error);
            let errors: Vec<&str> = errors.map(|(_, d)| d.code).collect();
            assert_eq!(errors, ["DT0471"], "{name}: {most} of {work}");
        }
        s.set_max_work(Some(work));
        assert_eq!(s.elab(&root).expect("a root").metrics.work, work, "{name}");
    }
}
