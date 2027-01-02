//! Processes without an edge that read a variable before they assign it (WS-5,
//! decision 0076): which have items, for which values, and which drivers and
//! variables are marked.
use super::{check_report, session, words};
use downto::api::{ElabRequest, Severity, WordLimits, WordReport};
use downto::dump;
use downto::word::Outcome;
use std::fmt::Write as _;

/// A design with one process, which waits for `on` and has the declarations and
/// the statements given.
fn design(on: &str, declarations: &str, statements: &str) -> String {
    format!(
        "library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;\n\
         entity top is\nend entity;\narchitecture rtl of top is\n\
         type pair is record f : std_logic; g : std_logic_vector(3 downto 0); end record;\n\
         type num is record f : integer range 0 to 3; g : std_logic; end record;\n\
         signal a, b, c, en, y, z, n : std_logic;\n\
         signal d, e, w, x : std_logic_vector(3 downto 0);\n\
         signal u, v : unsigned(3 downto 0);\n\
         signal i, j, k, l : integer range 0 to 3;\n\
         signal m, o : integer;\n\
         signal t, s : boolean;\n\
         signal h : num;\n\
         type pairs is array (0 to 3) of pair;\n\
         signal ps : pairs;\n\
         procedure both(p : in std_logic; variable q, r : inout std_logic) is\n\
         begin r := q; q := p; end procedure;\n\
         begin\nprocess ({on})\n{declarations}\nbegin\n{statements}\nend process;\n\
         end architecture;\n"
    )
}

/// The drivers with a settled value, with what has it, and then those without.
fn drivers(text: &str, report: &WordReport) -> [Vec<String>; 2] {
    let errors: Vec<_> = (report.diagnostics.iter())
        .filter(|(_, d)| d.severity == Severity::Error)
        .map(|(_, d)| &d.message)
        .collect();
    assert!(errors.is_empty(), "{errors:?}\n{text}");
    check_report(report);
    let dump = dump::word(report);
    let mut out = [Vec::new(), Vec::new()];
    let mut lines = dump.lines();
    while let Some(l) = lines.next() {
        let Some((_, item)) = l.split_once(": assign ") else {
            continue;
        };
        let (target, rest) = item.split_once(" : ").unwrap();
        let data = lines.next().unwrap().trim().strip_prefix("data: ").unwrap();
        // An operator of a package without its package and signature.
        let mut data = data.to_owned();
        while let Some((before, rest)) = data.split_once("ieee.") {
            let (name, rest) = rest.split_once("\"[").unwrap();
            let (_, rest) = rest.split_once(']').unwrap();
            data = format!("{before}{}{rest}", name.rsplit('"').next().unwrap());
        }
        let of = &mut out[usize::from(!rest.contains(", settled, "))];
        of.push(format!("{target}: {data}"));
    }
    out
}

/// The declarations, the statements, how often they run until nothing changes,
/// the settled drivers and the other ones.
type Case = (&'static str, &'static str, usize, &'static [&'static str], &'static [&'static str]);

/// The settled value is that of the process with its statements repeated, and
/// only the drivers that read a variable early are marked.
#[test]
fn a_settled_value_is_that_of_repeated_statements() {
    let cases: &[Case] = &[
        ("variable r : std_logic;", "y <= r; r := a;", 2, &["y: a"], &[]),
        ("variable r : std_logic;", "y <= r; z <= b; r := a;", 2, &["y: a"], &["z: b"]),
        // The last one to be assigned is read first.
        (
            "variable r1, r2, r3 : std_logic;",
            "y <= r1; r1 := r2; r2 := r3; r3 := a and b;",
            4,
            &["y: and(a, b)"],
            &[],
        ),
        // One that is swapped with a new value each time.
        ("variable r1, r2 : std_logic;", "y <= r2; both(a, r1, r2);", 3, &["y: a"], &[]),
        // Two drivers of one variable, and a variable on both sides.
        (
            "variable r : std_logic;",
            "y <= r and b; z <= r; r := a;",
            2,
            &["y: and(a, b)", "z: a"],
            &[],
        ),
        // Assigned, read and assigned again.
        (
            "variable r : std_logic;",
            "y <= r; r := a; z <= r; r := b;",
            2,
            &["y: b"],
            &["z: a"],
        ),
        (
            "variable r : std_logic;",
            "if en = '1' then y <= r; else y <= b; end if; r := a;",
            2,
            &["y: select (en = '1'): a, else b"],
            &[],
        ),
        (
            "variable r : std_logic;",
            "if en = '1' then r := b; end if; y <= r; r := a;",
            2,
            &["y: select (en = '1'): b, else a"],
            &[],
        ),
        // The condition is from the run before.
        (
            "variable r : boolean;",
            "if r then y <= a; else y <= b; end if; r := en = '1';",
            2,
            &["y: select (en = '1'): a, else b"],
            &[],
        ),
        // A condition that is known once the value is; without the rule it is
        // not computed, so there is nothing to compare with.
        (
            "variable r : std_logic;",
            "if r = '1' then y <= a; else y <= b; end if; r := '1';",
            0,
            &["y: a"],
            &[],
        ),
        // Parts of arrays and records, the parts of each on its own.
        (
            "variable r : std_logic_vector(3 downto 0);",
            "w <= r; r(3 downto 1) := d(3 downto 1); r(0) := a;",
            2,
            &["w: (3 downto 1 => d(3 downto 1), 0 => a)"],
            &[],
        ),
        (
            "variable r : std_logic_vector(3 downto 0);",
            "y <= r(2); z <= r(0); r(3 downto 1) := d(3 downto 1); r(0) := a;",
            2,
            &["y: d(3 downto 1)(2)", "z: a"],
            &[],
        ),
        (
            "variable r : std_logic_vector(3 downto 0);",
            "w <= r; for q in r'range loop r(q) := d(3 - q); end loop;",
            2,
            &["w: (3 => d(0), 2 => d(1), 1 => d(2), 0 => d(3))"],
            &[],
        ),
        (
            "variable r : pair;",
            "y <= r.f; w <= r.g; r := (a, d); r.f := b;",
            2,
            &["y: b", "w: (a, d).g"],
            &[],
        ),
        ("variable r : integer range 0 to 2;", "h <= (r, a); r := i when i < 2 else 0;", 2,
            &["h: ((select (i < 2): i, else 0), a)"], &[]),
        ("variable r : std_logic;", "x <= (1 => r, others => b); r := a;", 2, &["x: (1 => a, others => b)"], &[]),
        // A signal in an index of a prefix, for which the process waits too (WS-5).
        ("variable r : std_logic;", "y <= r; r := ps(i).f;", 2, &["y: ps(i).f"], &[]),
        // A part that is read early alone.
        (
            "variable r : std_logic_vector(3 downto 0);",
            "r(3) := a; y <= r(3); z <= r(0); r := d;",
            2,
            &["z: d(2 downto 0)(0)"],
            &["y: a"],
        ),
        // An index that fits, by its subtype and by its operands.
        ("variable r : integer range 0 to 3;", "y <= d(r); r := i;", 2, &["y: d(i)"], &[]),
        (
            "variable r : integer range 0 to 2;",
            "y <= d(r + 1); r := i - 1 when i > 0 else 0;",
            2,
            &["y: d(((select (i > 0): (i - 1), else 0) + 1))"],
            &[],
        ),
        // Arithmetic on vectors and numbers.
        (
            "variable r : unsigned(3 downto 0);",
            "v <= r + 1; r := u;",
            2,
            &["v: +(u, 1) as type 4"],
            &[],
        ),
        ("variable r : integer range 0 to 3;", "k <= 3 - r; r := i;", 2, &["k: (3 - i)"], &[]),
        ("variable r : integer range 0 to 3;", "k <= (r + j) mod 4; r := i;", 2, &["k: ((i + j) mod 4)"], &[]),
        // What can be an error, and has the same operands as in the source.
        (
            "variable r : boolean;",
            "m <= o / i; if en = '1' then l <= 0; elsif r then l <= 1; else l <= 2; end if; r := t;",
            2,
            &["l: select (en = '1'): 0, t: 1, else 2"],
            &["m: (o / i)"],
        ),
        // Another driver that reads a signal of the process.
        ("variable r : std_logic;", "y <= r; n <= b; z <= n; r := a;", 2, &["y: a"], &["z: n", "n: b"]),
    ];
    let mut failed = String::new();
    for (declarations, statements, runs, settled, others) in cases {
        let text = design("all", declarations, statements);
        let report = words(&text);
        let [found, rest] = drivers(&text, &report);
        if found != *settled || rest != *others {
            let refused = report.units[0].refusals.first().map(|r| &r.message);
            let _ = writeln!(failed, "{statements}\n  {found:?}\n  {rest:?}\n  {refused:?}");
            continue;
        }
        if *runs == 0 {
            continue;
        }
        let repeated = design("all", declarations, &format!("{statements}\n").repeat(*runs));
        let [none, all] = drivers(&repeated, &words(&repeated));
        assert!(none.is_empty(), "{repeated}");
        let mut both: Vec<&String> = found.iter().chain(&rest).collect();
        let mut all: Vec<&String> = all.iter().collect();
        both.sort();
        all.sort();
        assert_eq!(both, all, "{repeated}");
    }
    assert!(failed.is_empty(), "{failed}");
}

/// What does not settle, or could be an error that the source does not have,
/// stays refused.
#[test]
fn what_does_not_settle_is_refused() {
    const ERROR: &str = "an operation can be an error that the process does not have";
    const AGAIN: &str = "can change in a second run for the same signals";
    const OWN: &str = "which the process drives itself";
    let cases: &[(&str, &str, &str, &str)] = &[
        ("all", "variable r : std_logic;", "y <= r; r := r xor a;", AGAIN),
        ("all", "variable r, q : std_logic;", "y <= r; r := q; q := r and a;", AGAIN),
        ("all", "variable r : integer range 0 to 3;", "k <= r; r := (r + i) mod 4;", AGAIN),
        ("all", "variable r : std_logic;", "y <= r; if en = '1' then r := a; end if;", AGAIN),
        // It settles on the paths that read it, which is not looked for.
        ("all", "variable r : std_logic;", "y <= b; if en = '1' then y <= r; r := a; end if;", AGAIN),
        ("all", "variable r : std_logic_vector(3 downto 0);", "w <= r; r(i) := a;", AGAIN),
        ("all", "variable r : std_logic;", "if en = '1' then y <= r; end if; r := a;", AGAIN),
        ("all", "variable r : std_logic;", "if r = '1' then y <= b; end if; r := a;", AGAIN),
        ("all", "variable r : std_logic;", "if rising_edge(c) then z <= b; end if; y <= r; r := a;", AGAIN),
        ("all", "variable r : std_logic;", "y <= r; r := '1';", AGAIN),
        ("all", "variable r : std_logic;", "y <= r; n <= a; r := n;", OWN),
        ("all", "variable r : std_logic;", "y <= r and n; n <= a; r := b;", OWN),
        // By way of an operation in a variable.
        ("all", "variable r, q : integer range 0 to 3;", "k <= r; r := q + 1; q := i when i < 3 else 0;", ERROR),
        ("all", "variable r : integer;", "y <= d(r); r := o;", ERROR),
        ("all", "variable r : integer range 0 to 3;", "w(r + 1) <= a; r := i;", AGAIN),
        ("all", "variable r : integer range 0 to 3;", "w <= d; w(r + 1) <= a; r := i;", ERROR),
        ("all", "variable r : integer;", "m <= o / r; r := i;", ERROR),
        ("all", "variable r : integer;", "m <= o mod r; r := i;", ERROR),
        ("all", "variable r : integer;", "m <= o + r; r := o;", ERROR),
        ("all", "variable r : integer;", "k <= r; r := o;", ERROR),
        ("all", "variable r : integer;", "v <= to_unsigned(r, 4); r := o;", ERROR),
        ("all", "variable r : integer;", "v <= shift_left(u, r); r := o;", ERROR),
        ("all", "variable r : integer;", "m <= integer'succ(r); r := o;", ERROR),
        ("all", "variable r : integer;", "h <= (r, a); r := o;", ERROR),
        ("all", "variable r : integer;", "h <= (g => a, f => r); r := o;", ERROR),
        // A '-' is an error (LRM 10.9).
        ("all", "variable r : std_logic;",
            "case? r is when '1' => z <= b; when others => z <= a; end case?; r := a;", ERROR),
        // What the source evaluates in another case alone.
        ("all", "variable r : boolean;", "if r then m <= o / i; else m <= 0; end if; r := i > 0;", ERROR),
        ("all", "variable r : boolean;", "s <= r and o / i = 1; r := i > 0;", ERROR),
        ("all", "variable r : boolean;", "if r then w <= d and e(2 downto 0); else w <= d; end if; r := t;", ERROR),
        ("all", "variable r : boolean;", "if r then w <= d(7 downto 4); else w <= d; end if; r := t;", ERROR),
        ("all", "variable r : integer range 0 to 3;",
            "case r is when 0 => m <= 0; when others => m <= o / i; end case; r := i;", ERROR),
    ];
    let mut failed = String::new();
    for (on, declarations, statements, why) in cases {
        let report = words(&design(on, declarations, statements));
        check_report(&report);
        let refusals = &report.units[0].refusals;
        let message = refusals.first().map(|r| (r.reason.word(), r.message.as_str()));
        if !message.is_some_and(|(word, m)| word == "unsettled" && m.contains(why)) {
            let _ = writeln!(failed, "{statements}\n  {message:?}");
        }
    }
    assert!(failed.is_empty(), "{failed}");
    // What the settled value reads has to be in the list.
    let report = words(&design("b", "variable r : std_logic;", "y <= r and b; r := a;"));
    let r = &report.units[0].refusals[0];
    assert_eq!(r.reason.word(), "sensitivity", "{}", r.message);
}

/// The warning is at the first read, in the order of the source, that can have a
/// value from before the run, and names the first assignment of what a run
/// leaves.
#[test]
fn the_first_early_read_is_told() {
    let cases = [
        ("variable r : std_logic;", "z <= b; y <= /*r*/r; n <= r; /*a*/r := a;"),
        // Assigned on one path, or in some elements.
        ("variable r : std_logic;", "if en = '1' then r := b; z <= r; else z <= a; end if; y <= /*r*/r; /*a*/r := a;"),
        ("variable r : std_logic;",
            "z <= b; if en = '1' then r := b; elsif t then z <= a; end if; \
             if t then y <= b; else y <= /*r*/r; end if; /*a*/r := a;"),
        ("variable r : std_logic_vector(3 downto 0);",
            "r := (others => b) when t; r(i) := b; w <= /*r*/r; /*a*/r := d;"),
        ("variable r : std_logic_vector(3 downto 0);",
            "r(3) := a; z <= r(3); w <= /*r*/r; /*a*/r(1 downto 0) := \"00\"; r(3 downto 2) := e(1 downto 0);"),
        // Two assignments on two paths.
        ("variable r : std_logic;",
            "y <= /*r*/r; r := 'X'; if en = '1' then /*a*/r := a; else r := b; end if;"),
        // The procedure stands before the statements.
        ("variable r : std_logic;\nprocedure q is begin z <= /*r*/r; end procedure;",
            "y <= r; q; /*a*/r := a;"),
        // No driver depends on the first one.
        ("variable r : std_logic;", "assert r = '1'; y <= /*r*/r; /*a*/r := a;"),
    ];
    for (declarations, statements) in cases {
        let text = design("all", declarations, statements);
        let report = words(&text);
        check_report(&report);
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let [early] = w.processes[0].early.as_slice() else {
            panic!("{text}\n{}", dump::word(&report));
        };
        let after = |mark: &str| text.find(mark).unwrap() + mark.len();
        let at = [early.read, early.assigned].map(|s| d.span(s).start);
        assert_eq!(at, [after("/*r*/"), after("/*a*/")], "{text}");
        let list = report.diagnostics.iter().filter(|(_, d)| d.code == "DT0922");
        let list: Vec<_> = list.map(|(_, d)| (d.span.range.start, d.related[0].0.range.start)).collect();
        assert_eq!(list, [(at[0], at[1])], "{text}");
    }
}

/// A long chain of variables takes work that grows with its length and no
/// faster (WS-15).
#[test]
fn a_chain_of_variables_is_linear() {
    let n = if cfg!(debug_assertions) { 300 } else { 3_000 };
    let run = move || {
        for n in [n, 4 * n] {
            let (mut names, mut body) = (Vec::new(), String::from("y <= r0;\n"));
            for k in 0..n {
                names.push(format!("r{k}"));
                // Each has the one after it twice.
                let _ = writeln!(body, "r{k} := r{} xor (r{} and b);", k + 1, k + 1);
            }
            let declarations = format!("variable {}, r{n} : std_logic;", names.join(", "));
            let text = design("all", &declarations, &format!("{body}r{n} := a;"));
            let s = session(&[("t.vhd", "work", &text)]);
            let limits = WordLimits {
                max_steps: 40 * n as u64,
            };
            let report = s.word(&ElabRequest::new("work", "top"), limits).unwrap();
            check_report(&report);
            let w = &report.units[0];
            assert!(w.refusals.is_empty(), "{}", w.refusals[0].message);
            assert!(w.exprs.len() < 3 * n, "{} entries", w.exprs.len());
            assert_eq!(w.processes[0].early.len(), n + 1);
        }
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Strict mode makes an error of each variable, and then no unit has items. The
/// design and all other diagnostics are the same (WS-13, decision 0033).
#[test]
fn strict_mode_refuses_the_run() {
    let early = design("all", "variable r : std_logic;", "y <= r; r := a; z <= d(0);");
    let other = design("all", "variable r : std_logic;", "r := a; y <= r;");
    let both = early.replace(
        "begin\nprocess",
        "begin\nprocess (all) variable r : std_logic; begin n <= r; r := not r; end process;\nprocess",
    );
    for (text, count) in [(&early, 1), (&other, 0), (&both, 1)] {
        let mut s = session(&[("t.vhd", "work", text)]);
        let req = ElabRequest::new("work", "top");
        let run = |s: &downto::api::Session| {
            let report = s.word(&req, WordLimits::default()).unwrap();
            let list = report.diagnostics.iter().map(|(_, d)| {
                let related: Vec<_> = d.related.iter().map(|r| (r.0.range.clone(), &r.1)).collect();
                let place = (d.span.range.clone(), d.code, d.message.clone());
                (d.severity, format!("{place:?} {related:?}"))
            });
            let list: Vec<_> = list.collect();
            (list, report)
        };
        let (found, report) = run(&s);
        check_report(&report);
        s.set_strict(true);
        let (strict, refused) = run(&s);
        assert!(report.design == refused.design, "{text}");
        let texts = |l: &[(Severity, String)]| l.iter().map(|d| d.1.clone()).collect::<Vec<_>>();
        assert_eq!(texts(&found), texts(&strict));
        let errors = strict.iter().filter(|d| d.0 == Severity::Error);
        let errors: Vec<_> = errors.map(|d| d.1.contains("DT0922")).collect();
        assert_eq!(errors, vec![true; count]);
        assert!(found.iter().all(|d| d.0 == Severity::Warning));
        let has_items = |r: &WordReport| r.units.iter().any(|w| !w.items.is_empty());
        assert!(has_items(&report));
        assert_eq!(has_items(&refused), count == 0);
        let is_plain = |r: &WordReport| {
            let all = r.units[0].processes.iter();
            all.filter(|p| matches!(p.outcome, Outcome::Refused(_))).all(|p| p.early.is_empty())
        };
        assert!(is_plain(&report) && is_plain(&refused));
    }
}
