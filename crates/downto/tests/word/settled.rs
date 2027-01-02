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
         type nums is array (0 to 3) of integer range 0 to 3;\n\
         signal ks : nums;\n\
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
        // A condition from the run before selects values that fit.
        ("variable r : std_logic;", "if r = '1' then k <= i; else k <= 0; end if; r := b;", 2,
            &["k: select (b = '1'): i, else 0"], &[]),
        ("variable r : std_logic;", "if r = '1' then k <= 3 - i; else k <= (i + j) mod 3; end if; r := b;", 2,
            &["k: select (b = '1'): (3 - i), else ((i + j) mod 3)"], &[]),
        ("variable r : std_logic; variable q : integer range 0 to 3;",
            "if r = '1' then q := i; else q := 3; end if; y <= d(q); r := b;", 2,
            &["y: d((select (b = '1'): i, else 3))"], &[]),
        // The source evaluates these in each run, whatever the variable has.
        ("variable r : std_logic; variable q : integer;",
            "q := o / i; if r = '1' then m <= q; else m <= 0; end if; r := b;", 2,
            &["m: select (b = '1'): (o / i), else 0"], &[]),
        ("variable r : std_logic; variable q : integer range 0 to 3;",
            "q := o; m <= q when r = '1' else 0; r := b;", 2,
            &["m: select (b = '1'): o, else 0"], &[]),
        ("variable r : std_logic;", "k <= i - 1; y <= r; r := b;", 2, &["y: b"], &["k: (i - 1)"]),
        // The path behind the join does not depend on the variable.
        ("variable r : std_logic;", "if r = '1' then y <= a; else y <= b; end if; k <= i - 1; r := b;", 2,
            &["y: select (b = '1'): a, else b"], &["k: (i - 1)"]),
        ("variable r : std_logic;",
            "y <= a; for q in 0 to 1 loop next when r = '1'; y <= b; end loop; k <= i - 1; r := b;", 2,
            &["y: select expr 6: (select expr 6: a, else b), else b"], &["k: (i - 1)"]),
        // Checks that are dropped, and hold for each value.
        ("variable r : integer range 0 to 3; variable q : integer range 0 to 6;", "q := r + j; m <= q; r := i;", 2,
            &["m: (i + j)"], &[]),
        ("variable r : integer range 0 to 3;\nfunction f(p : integer range -3 to 3) return natural is\n\
            begin return p + 3; end function;", "m <= f(r - j); r := i;", 2, &["m: ((i - j) + 3)"], &[]),
        // An assertion has no result.
        ("variable r : integer range 0 to 3;", "assert 3 / r = 1; k <= r; r := i;", 2, &["k: i"], &[]),
        // Slices with bounds that are not static.
        ("variable r : std_logic_vector(1 downto 0);", "w <= d; w(j + 1 downto j) <= r; r := e(1 downto 0);", 2,
            &["w: d with ((j + 1) downto j) => e(1 downto 0)"], &[]),
        ("variable r : std_logic_vector(3 downto 0);", "w <= d; w(j + 1 downto j) <= r(k + 1 downto k); r := e;", 2,
            &["w: d with ((j + 1) downto j) => e((k + 1) downto k) as type 14"], &[]),
        ("variable r : integer range 0 to 2;",
            "w <= d; w(r + 1 downto r) <= e(1 downto 0); r := i mod 3;", 2,
            &["w: d with ((expr 6 + 1) downto expr 6) => e(1 downto 0)"], &[]),
        ("variable r : integer range 0 to 2;",
            "w <= d; w(1 downto 0) <= e(r + 1 downto r); r := i mod 3;", 2,
            &["w(1 downto 0): e((expr 6 + 1) downto expr 6) as type 13"], &["w(3 downto 2): d(3 downto 2)"]),
        // A slice whose bounds alone move, by its position.
        ("variable r : integer range 0 to 2;", "w <= (d(r + 1 downto r), others => a); r := i mod 3;", 2,
            &["w: (d((expr 5 + 1) downto expr 5), others => a)"], &[]),
        ("variable r : integer range 0 to 2;", "w <= (3 downto 2 => d(r + 1 downto r), 1 => a, 0 => b); r := i mod 3;", 2,
            &["w: (3 downto 2 => d((expr 6 + 1) downto expr 6), 1 => a, 0 => b)"], &[]),
        ("variable r : integer range 0 to 2;", "s <= d(r + 1 downto r) = e(1 downto 0); r := i mod 3;", 2,
            &["s: (d((expr 6 + 1) downto expr 6) = e(1 downto 0))"], &[]),
        // Its range does not depend on the variable, and neither does what is an
        // error for some values of it.
        ("variable r : std_logic;", "y <= r; z <= d(i downto 0)(j); r := a;", 2,
            &["y: a"], &["z: d(i downto 0)(j)"]),
        ("variable r : std_logic;", "y <= r; w <= d; w(i downto 0)(j) <= b; r := a;", 2,
            &["y: a"], &["w: d with (i downto 0)(j) => b"]),
        ("variable r : std_logic;", "w <= (r, d(i downto 0), others => '0'); r := a;", 2,
            &["w: (a, d(i downto 0), others => '0')"], &[]),
        // A call behind each operator that can leave it out.
        ("variable r : boolean;\nfunction f(p : integer range 0 to 3) return boolean is begin return p = 1; \
            end function;", "s <= r nand f(i); r := t;", 2, &["s: (t nand (i = 1))"], &[]),
        ("variable r : boolean;\nfunction f(p : integer range 0 to 3) return boolean is begin return p = 1; \
            end function;", "s <= r nor f(i); r := t;", 2, &["s: (t nor (i = 1))"], &[]),
        ("variable r : boolean;\nfunction f(p : natural) return boolean is begin return p = 1; \
            end function;", "s <= t nand f(i - 1); k <= 1 when r else 0; r := t;", 2,
            &["k: select t: 1, else 0"], &["s: (t nand ((i - 1) = 1))"]),
        // Each transport delay leaves the transaction of the last run alone.
        ("variable r : std_logic;", "y <= transport r xor b after 2 ns; r := a;", 2, &["y: xor(a, b)"], &[]),
        ("variable r : std_logic;", "y <= reject 0 ns inertial r xor b after 2 ns; r := a;", 2, &["y: xor(a, b)"], &[]),
        ("variable r : std_logic;", "y <= r; z <= b after 2 ns; r := a;", 0, &["y: a"], &["z: b"]),
        // The value does not depend on the variable: the item is that of the
        // source, and only the one of another driver is settled. Without the rule
        // the choice stays, so there is nothing to compare with.
        ("variable r : std_logic;", "if r = '1' then y <= b; else y <= b; end if; z <= r; r := a;", 0,
            &["z: a"], &["y: b"]),
        ("variable r : std_logic;", "if r = '1' then y <= b; else y <= b; end if; r := a;", 0, &[], &["y: b"]),
        ("variable r : std_logic;", "y <= r; if r = '1' then z <= n; else z <= n; end if; n <= b; r := a;", 0,
            &["y: a"], &["z: n", "n: b"]),
        // A concatenation of what is in the element and the index subtype.
        ("variable r : std_logic;", "w <= d(2 downto 0) & r; r := a;", 2, &["w: (d(2 downto 0) & a) as type 3"], &[]),
        ("variable r : std_logic;", "w <= r & d(1 downto 0) & r; r := a;", 2, &["w: ((a & d(1 downto 0)) & a) as type 3"], &[]),
        ("variable r : std_logic;", "v <= u(2 downto 0) & r; r := a;", 2, &["v: (u(2 downto 0) & a) as type 4"], &[]),
        ("variable r : bit;", "s <= bit_vector'(\"01\") & r = \"011\"; r := '1' when t else '0';", 2, &["s: ((\"01\" (0 to 1) & (select t: '1', else '0')) = \"011\" (0 to 2))"], &[]),
        ("type ints is array (natural range <>) of integer range 0 to 3; variable r : integer range 0 to 3;",
            "s <= ints'(i, j) & r = ints'(i, j, 2); r := i;", 2, &["s: ((type 12'((i, j)) & i) = type 13'((i, j, 2)))"], &[]),
        ("type ints is array (natural range <>) of integer range 0 to 3; variable r : integer range 0 to 3;",
            "s <= (r - 1) & ints'(i, j) = ints'(2, i, j); r := i / 2 + 1;", 2, &["s: (((((i / 2) + 1) - 1) & type 13'((i, j))) = type 14'((2, i, j)))"], &[]),
        ("subtype small is integer range 0 to 3; type flags is array (small range <>) of boolean; variable r : boolean;",
            "y <= a when r and flags'(t, s) & flags'(t, t) = flags'(t, t, t, t) else b; r := t;", 2, &["y: select (t and ((type 13'((t, s)) & type 13'((t, t))) = type 14'((t, t, t, t)))): a, else b"], &[]),
        ("type words is array (natural range <>) of std_logic_vector(3 downto 0); variable r : std_logic_vector(3 downto 0);",
            "s <= words'(d, e) & r = words'(d, e, w); r := d;", 2, &["s: ((type 12'((d, e)) & d) = type 13'((d, e, w)))"], &[]),
        // An aggregate for a slice, with the index range that it has there.
        ("variable r : integer range 0 to 3;", "w <= d; w(r + 1 downto r) <= (1 => a, 0 => b); r := i / 2;", 2,
            &["w: d with ((expr 7 + 1) downto expr 7) => (1 => a, 0 => b)"], &[]),
        ("variable r : integer range 0 to 3;", "w <= d; w(r + 1 downto r) <= (others => a); r := i / 2;", 2,
            &["w: d with ((expr 6 + 1) downto expr 6) => (others => a)"], &[]),
        ("variable r : std_logic;", "for z in 0 to 1 loop w(2 * z + 1 downto 2 * z) <= (1 => r, 0 => b); end loop; \
            r := a;", 2, &["w(3 downto 2): expr 2 as type 15", "w(1 downto 0): expr 2"], &[]),
        ("variable r : std_logic;", "w <= d; for z in 0 to 1 loop w(z - 1 downto 0) <= (others => r); end loop; \
            r := a;", 2, &["w(0 downto 0): (others => a)"], &["w(3 downto 1): d(3 downto 1)"]),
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
    const DELAY: &str = "has a pulse rejection limit";
    const BIT: &str = "variable r : std_logic;";
    const UP: &str = "variable r : integer range 0 to 3;";
    const FORMAL: &str = "variable r : integer range 0 to 3;\n\
        function f(p : std_logic_vector) return std_logic is begin return p(2); end function;";
    const CALL: &str = "variable r : boolean;\n\
        function f(p : natural) return boolean is begin return p mod 2 = 1; end function;";
    const INTS: &str = "type ints is array (natural range <>) of integer range 0 to 3;\n\
        variable p : ints(0 to 1); variable q : ints(0 to 2); variable r : integer range 0 to 3; variable e : boolean;";
    const COLORS: &str = "type color is (red, green, blue); subtype warm is color range red to green;\n\
        type colors is array (natural range <>) of warm; variable p : colors(0 to 1); variable r : color;";
    const FLAGS: &str = "subtype small is integer range 0 to 3; type flags is array (small range <>) of boolean;\n\
        variable p, q : flags(0 to 2); variable r : boolean;";
    const WORDS: &str = "type words is array (natural range <>) of std_logic_vector(3 downto 0);\n\
        variable p : words(0 to 3); variable r : boolean;";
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
        // A value that a condition from the run before selects, and that does not
        // fit the target.
        ("all", BIT, "if r = '1' then k <= i - 1; else k <= 0; end if; r := b;", ERROR),
        ("all", BIT, "if r = '1' then k <= 0; else k <= i - 1; end if; r := b;", ERROR),
        ("all", BIT, "k <= 0; if r = '1' then k <= i - 1; end if; r := b;", ERROR),
        ("all", BIT, "case r is when '1' => k <= i - 1; when others => k <= 0; end case; r := b;", ERROR),
        ("all", BIT, "k <= 0; if a = '1' then if r = '1' then k <= i - 1; end if; end if; r := b;", ERROR),
        ("all", BIT, "k <= 0; if r = '1' then if a = '1' then k <= i - 1; end if; end if; r := b;", ERROR),
        ("all", BIT, "if a = '1' then k <= 1; elsif r = '1' then k <= i - 1; else k <= 0; end if; r := b;", ERROR),
        // The source looks at the second condition only where the first is not.
        ("all", BIT, "if r = '1' then k <= 1; elsif i / j = 1 then k <= 2; else k <= 0; end if; r := b;", ERROR),
        ("all", BIT, "k <= i - 1 when r = '1' else 0; r := b;", ERROR),
        ("all", BIT, "h <= (0, a); if r = '1' then h.f <= i - 1; end if; r := b;", ERROR),
        ("all", BIT, "h <= (i - 1, a) when r = '1' else (0, a); r := b;", ERROR),
        ("all", BIT, "ks <= (others => 0); if r = '1' then ks(1) <= i - 1; end if; r := b;", ERROR),
        ("all", BIT, "ks <= (others => 0); if r = '1' then ks(j) <= i - 1; end if; r := b;", ERROR),
        ("all", BIT, "ks <= (others => 0); if r = '1' then ks(i - 1) <= 1; end if; r := b;", ERROR),
        ("all", BIT, "ks <= (others => i - 1) when r = '1' else (others => 0); r := b;", ERROR),
        ("all", BIT, "if r = '1' then (k, y) <= num'(i - 1, a); else k <= 0; y <= b; end if; r := b;", ERROR),
        ("all", BIT, "if r = '1' then k <= to_integer(u); else k <= 0; end if; r := b;", ERROR),
        ("all", BIT, "if r = '1' then k <= o; else k <= 0; end if; r := b;", ERROR),
        ("all", "variable r : std_logic; variable q : integer;",
            "if r = '1' then q := i - 1; else q := 0; end if; y <= d(q); r := b;", ERROR),
        // Behind a jump, and in a call.
        ("all", BIT, "k <= 0; for q in 0 to 1 loop exit when r = '1'; k <= i - 1; end loop; r := b;", ERROR),
        ("all", "variable r : std_logic;\nprocedure p is begin if r = '1' then return; end if; k <= i - 1; \
            end procedure;", "k <= 0; p; r := b;", ERROR),
        ("all", "variable r : boolean;\nfunction f(p : integer) return boolean is begin return 3 / p = 1; \
            end function;", "s <= r and f(i); r := t;", ERROR),
        ("all", "variable r : boolean;\nfunction f(p : integer) return boolean is begin return 3 / p = 1; \
            end function;", "if r then k <= 1; elsif f(i) then k <= 2; else k <= 0; end if; r := t;", ERROR),
        // Checks of subtypes that the settled value does not have.
        ("all", "variable r, q : integer range 0 to 3;", "q := r + j; m <= q; r := i;", ERROR),
        ("all", "variable r, q : integer range 0 to 3;", "q := r + j; q := 0; m <= r; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : num;", "q.g := a; q.f := r + j; m <= q.f; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : nums;",
            "q := (others => 0); q(j) := r + 1; m <= q(0); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : nums;",
            "q := (others => 0); q(r + 1) := 1; q := (others => 1); m <= q(0) + r; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : num;",
            "q := (r + j, a); m <= q.f; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : integer range 0 to 2; variable p : std_logic;",
            "(q, p) := num'(r, a); m <= q; r := i;", ERROR),
        // The index of a name in a variable.
        ("all", "variable r : integer range 0 to 3; variable q : std_logic_vector(3 downto 0);",
            "q := d; y <= q(r + 1); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\nfunction f(p : integer range 0 to 3) return integer is\n\
            begin return p; end function;", "m <= f(r + j); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\nsubtype low is integer range 0 to 3;\n\
            function f(p : integer) return low is begin return p; end function;",
            "m <= f(r + j); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\nfunction f(p : integer) return integer is\n\
            variable q : integer range 0 to 3; begin q := p; return q; end function;",
            "m <= f(r + j); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\nfunction f(p : integer) return integer is\n\
            variable q : integer range 0 to 3 := p; begin return q; end function;",
            "m <= f(r + j); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\nfunction f(p : integer) return integer is\n\
            constant q : integer range 0 to 3 := p; begin return q; end function;",
            "m <= f(r + j); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : integer;\n\
            procedure f(p : in integer range 0 to 3; variable q : out integer) is begin q := p; end procedure;",
            "f(r + j, q); m <= q; r := i;", ERROR),
        ("all", "variable r, q : integer range 0 to 3;\n\
            procedure f(p : in integer; variable q : out integer) is begin q := p; end procedure;",
            "f(r + j, q); m <= q; r := i;", ERROR),
        // One that no driver depends on.
        ("all", "variable r : std_logic; variable q : integer;", "y <= r; q := q + 1; r := b;", ERROR),
        // Slices whose bounds or whose length the source checks.
        ("all", "variable r : integer range 0 to 3;",
            "w <= d; w(r + 1 downto r) <= e(1 downto 0); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;",
            "w <= d; w(1 downto 0) <= e(r + 1 downto r); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;",
            "w <= d; w(j + 1 downto j)(r) <= a; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;",
            "w <= d; w(r downto j) <= e(1 downto 0); r := i;", ERROR),
        ("all", BIT, "w <= d; if r = '1' then w(i downto j) <= e(1 downto 0); end if; r := b;", ERROR),
        ("all", BIT, "w <= d; if r = '1' then w(1 downto 0) <= e(i downto j); end if; r := b;", ERROR),
        // The index range or the length of an operand is from the run before, and
        // the index, or what it stands next to, is not (LRM 8.4, 8.5, 9.3.3.3).
        ("all", UP, "y <= d(r downto 0)(2); r := i;", ERROR),
        ("all", UP, "y <= d(r downto 0)(j); r := i;", ERROR),
        ("all", UP, "y <= d(r + 1 downto r)(2); r := i / 2;", ERROR),
        ("all", UP, "y <= d(3 downto 0)(r downto 0)(0); r := i;", ERROR),
        ("all", UP, "x <= d; x(1 downto 0) <= d(r downto 0)(2 downto 1); r := i;", ERROR),
        ("all", UP, "x <= d; x(1 downto 0) <= d(r downto 0)(j + 1 downto j); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; type mem is array (0 to 3) of std_logic_vector(3 downto 0); \
            variable q : mem;", "q := (others => d); y <= q(0 to r)(2)(1); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : std_logic_vector(0 to 3);",
            "q := d; y <= q(0 to r)(2); r := i;", ERROR),
        ("all", UP, "w <= d; w(r downto 0)(2) <= a; r := i;", ERROR),
        ("all", UP, "w <= d; w(r downto 0)(j) <= a; r := i;", ERROR),
        ("all", UP, "w <= d; w(r downto 0)(2 downto 1) <= e(1 downto 0); r := i;", ERROR),
        ("all", UP, "w <= d; w(3 downto 0)(r downto 0)(2 downto 1)(1) <= a; r := i;", ERROR),
        ("all", UP, "w <= d; w(r downto 0)(j + 1 downto j) <= e(1 downto 0); r := i;", ERROR),
        ("all", UP, "ks <= (others => 0); ks(0 to r)(2) <= 1; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : std_logic_vector(3 downto 0);",
            "q := d; q(r downto 0)(2) := a; w <= q; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : std_logic_vector(3 downto 0);\n\
            procedure f(variable p : out std_logic) is begin p := a; end procedure;",
            "q := d; f(q(r downto 0)(2)); w <= q; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3; variable q : std_logic_vector(3 downto 0);\n\
            procedure f(variable p : out std_logic_vector(1 downto 0)) is begin p := \"01\"; end procedure;",
            "q := d; f(q(r downto 0)); w <= q; r := i;", ERROR),
        ("all", UP, "y <= ps(1).g(r downto 0)(2); r := i;", ERROR),
        ("all", UP, "y <= ps(r).g(i downto 0)(j + 1); r := i;", ERROR),
        // The same where the variable decides that the source looks at all.
        ("all", BIT, "if r = '1' then y <= d(i downto 0)(2); else y <= a; end if; r := b;", ERROR),
        ("all", BIT, "w <= d; if r = '1' then w(i downto 0)(2) <= a; end if; r := b;", ERROR),
        ("all", BIT, "w <= d; if r = '1' then w <= ('1', d(i downto 0), others => '0'); end if; r := b;", ERROR),
        // The elements of an aggregate (LRM 9.3.3.3).
        ("all", UP, "w <= ('1', d(r downto 0), others => '0'); r := i;", ERROR),
        ("all", UP, "w <= (d(r downto 0), others => '0'); r := i;", ERROR),
        ("all", UP, "w <= ('1', d(r downto 0)); r := i;", ERROR),
        ("all", UP, "w <= (3 downto 2 => d(r downto 0), others => '0'); r := i;", ERROR),
        ("all", UP, "w <= (d(r + 1 downto r), a, b); r := i / 2;", ERROR),
        ("all", UP, "w <= d(r + 1 downto r) & \"00\"; r := i / 2;", ERROR),
        // Each element of a concatenation is one of the element subtype, and its
        // bounds are values of the index subtype (LRM 9.2.5).
        ("all", INTS, "p := (i, j); q := (r - 1) & p; m <= q(0); r := i;", ERROR),
        ("all", INTS, "p := (i, j); q := p & (r - 1); m <= q(0); r := i;", ERROR),
        ("all", INTS, "p := (i, j); s <= p & (r - 1) = p & 2; r := i;", ERROR),
        ("all", INTS, "p := (i, j); s <= (r + 1) & p = 2 & p; r := i;", ERROR),
        ("all", INTS, "p := (i, j); s <= (r - 1) & j = p; r := i;", ERROR),
        ("all", INTS, "p := (i, j); s <= j & (r - 1) = p; r := i;", ERROR),
        ("all", INTS, "p := (i, j); s <= e and p & (i - 1) = p & 2; e := t;", ERROR),
        ("all", INTS, "p := (i, j); s <= e and (i - 1) & p = 2 & p; e := t;", ERROR),
        ("all", INTS, "p := (i, j); q := (1, 1, 1); if e then q := p & o; end if; m <= q(2); e := t;", ERROR),
        ("all", "type many is array (natural range <>) of natural; variable p : many(0 to 1);\n\
            variable r : integer range 0 to 3;", "p := (i, j); s <= p & (r - 1) = p & 2; r := i;", ERROR),
        ("all", "type many is array (natural range <>) of natural; variable p : many(0 to 1); variable r : boolean;",
            "p := (i, j); s <= r and (i - 1) & p = 2 & p; r := t;", ERROR),
        ("all", COLORS, "s <= p & r = p & red; r := blue when t else red;", ERROR),
        ("all", COLORS, "s <= r & p = red & p; r := blue when t else red;", ERROR),
        ("all", FLAGS, "p := (t, t, t); q := (t, false, t); s <= r and p & q = q & p; r := t;", ERROR),
        ("all", FLAGS, "p := (t, t, t); s <= r and p & p(0 to 1) = p(0 to 1) & p; r := t;", ERROR),
        ("all", FLAGS, "p := (t, t, t); q := p; s <= r and (p & t) & t = (t & q) & t; r := t;", ERROR),
        ("all", WORDS, "p := (others => d); s <= r and p(0 to 2) & d(2 downto 0) = p; r := t;", ERROR),
        ("all", WORDS, "p := (others => d); s <= r and d(2 downto 0) & p(0 to 2) = p; r := t;", ERROR),
        // An element that is an array has the index range of the element subtype.
        ("all", WORDS, "p := (others => d); s <= r and p(0 to 2) & x(i / 4 + 3 downto i / 4) = p; r := t;", ERROR),
        // An aggregate for a slice that moves, or in a loop.
        ("all", UP, "w <= d; w(r + 1 downto r) <= (others => a); r := i;", ERROR),
        ("all", UP, "w <= d; w(r + 1 downto r) <= (1 => a, 0 => b); r := i;", ERROR),
        ("all", UP, "w <= d; w(r + 1 downto r)(1 downto 0) <= (1 => a, 0 => b); r := i / 2;", ERROR),
        ("all", BIT, "w <= d; for z in 0 to 1 loop if r = '1' then \
            w(2 * z + 1 downto 2 * z) <= (others => d(i - 1)); end if; end loop; r := b;", ERROR),
        ("all", BIT, "w <= d; for z in 0 to 0 loop if r = '1' then \
            w(z + 2 downto z) <= (d(i downto 0), others => b); end if; end loop; r := b;", ERROR),
        ("all", BIT, "w <= d; for z in 0 to 0 loop if r = '1' then \
            w(z + 2 downto z) <= (b, d(i downto 0)); end if; end loop; r := b;", ERROR),
        // The one for a null slice has no element for the choice, which is no error
        // (LRM 9.3.3.3), but it has no range that holds the choice either.
        ("all", BIT, "w <= d; for z in 0 to 1 loop w(z - 1 downto 0) <= (0 => r, others => b); end loop; \
            r := a;", ERROR),
        ("all", BIT, "w <= d; for z in 0 to 1 loop if r = '1' then w(z - 1 downto 0) <= (others => d(i - 1)); \
            end if; end loop; r := b;", ERROR),
        // Operands of other operations.
        ("all", UP, "s <= (d(r downto 0) and e(1 downto 0)) = \"00\"; r := i;", ERROR),
        ("all", UP, "w <= d(3 downto r + 1) & e(r downto 0); r := i;", ERROR),
        ("all", UP, "w <= std_logic_vector(unsigned(d(r downto 0))); r := i;", ERROR),
        ("all", UP, "w <= std_logic_vector'(d(r downto 0)); r := i;", ERROR),
        // The source does not look at these where the variable has another value.
        ("all", BIT, "w <= d; if r = '1' then w <= (3 downto 1 => d(i / 2 + 1 downto i / 2), others => '0'); \
            end if; r := b;", ERROR),
        ("all", BIT, "w <= d; if r = '1' then w <= (a, b, c, d(i / 2 + 1 downto i / 2), others => '0'); \
            end if; r := b;", ERROR),
        ("all", BIT, "w <= d; if r = '1' then w <= (a, d(i / 2 + 1 downto i / 2)); end if; r := b;", ERROR),
        // Operations that are no error for any length are refused as well.
        ("all", UP, "s <= d(r downto 0) = e(1 downto 0); r := i;", ERROR),
        ("all", UP, "v <= resize(unsigned(d(r downto 0)), 4); r := i;", ERROR),
        ("all", UP, "case d(r downto 0) is when \"01\" => y <= a; when others => y <= b; end case; r := i;", ERROR),
        // A conversion checks the elements and the bounds (LRM 9.3.6).
        ("all", "type big is array (0 to 3) of integer; variable r : big;",
            "ks <= nums(r); r := (others => o);", ERROR),
        ("all", "type ones is array (positive range <>) of std_logic; variable r : boolean;",
            "if r then s <= ones(d(1 downto 0)) = ones'(\"01\"); else s <= t; end if; r := t;", ERROR),
        ("all", "type ones is array (positive range <>) of std_logic; variable r : boolean;",
            "if r then s <= ones(d(j + 1 downto j)) = ones'(\"01\"); else s <= t; end if; r := t;", ERROR),
        ("all", "type ones is array (positive range <>) of std_logic; variable r : boolean;",
            "if r then s <= ones'(0 => a, 1 => b) = ones'(\"01\"); else s <= t; end if; r := t;", ERROR),
        ("all", "type part is record g : std_logic_vector; end record; variable r : integer range 0 to 3;\n\
            function f(p : part) return std_logic is begin return '1'; end function;",
            "y <= f((g => d(r downto 0))); k <= r; r := i;", ERROR),
        // What an open formal takes over (LRM 5.3.2.2).
        ("all", "variable r : integer range 0 to 3;\nfunction f(p : std_logic_vector) return std_logic is\n\
            alias q : std_logic_vector(3 downto 0) is p; begin return '1'; end function;",
            "y <= f(d(r downto 0)); k <= r; r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\nfunction f(p : std_logic_vector) return std_logic is\n\
            alias q : std_logic_vector(p'left downto 0) is p; begin return '1'; end function;",
            "y <= f(d(r / 2 + 1 downto r / 2)); k <= r; r := i;", ERROR),
        ("all", FORMAL, "y <= f(d(r downto 0)); r := i;", ERROR),
        ("all", FORMAL, "y <= f(d(r + 1 downto r)); r := i / 2;", ERROR),
        ("all", "variable r : integer range 0 to 3;\n\
            function f(p : std_logic_vector) return std_logic is\n\
            alias q : std_logic_vector(p'length - 1 downto 0) is p; begin return q(2); end function;",
            "y <= f(d(r downto 0)); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\n\
            function f(p : std_logic_vector) return std_logic is constant q : std_logic_vector := p;\n\
            begin return q(2); end function;", "y <= f(d(r downto 0)); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\n\
            function f(q : std_logic_vector; p : integer) return std_logic_vector is\n\
            begin return q(p downto 0); end function;",
            "y <= f(d, r)(2); r := i;", ERROR),
        ("all", "variable r : integer range 0 to 3;\n\
            function f(p : std_logic_vector) return std_logic is begin return p(1); end function;",
            "y <= f(p => d(r downto 0)(3 downto 1)); r := i;", ERROR),
        // The source evaluates the right operand for some values of the left one
        // alone, which holds for these four (LRM 9.2.2).
        ("all", CALL, "s <= r and f(i - 1); r := t;", ERROR),
        ("all", CALL, "s <= r or f(i - 1); r := t;", ERROR),
        ("all", CALL, "s <= r nand f(i - 1); r := t;", ERROR),
        ("all", CALL, "s <= r nor f(i - 1); r := t;", ERROR),
        ("all", CALL, "if r nand f(i - 1) then k <= 1; else k <= 0; end if; r := t;", ERROR),
        ("all", CALL, "s <= t and not (r nor f(i - 1)); r := t;", ERROR),
        ("all", CALL, "s <= (r nand f(i - 1)) or t; r := t;", ERROR),
        ("all", CALL, "s <= not (t nor (r nand f(i - 1))); r := t;", ERROR),
        ("all", CALL, "m <= boolean'pos(r nand f(i - 1)); r := t;", ERROR),
        ("all", CALL, "s <= f(boolean'pos(r nor f(i - 1))); r := t;", ERROR),
        ("all", "variable r : bit;\nfunction f(p : natural) return bit is begin return bit'val(p mod 2); \
            end function;", "s <= (r nand f(i - 1)) = '1'; r := to_bit(a);", ERROR),
        ("all", "variable r : boolean;\nfunction f(p : natural) return boolean is begin return p = 1; end function;\n\
            procedure g(p : in boolean) is begin s <= p; end procedure;", "g(r nand f(i - 1)); r := t;", ERROR),
        // The value of the first run for the same signals would remove one that is
        // still to come (LRM 10.5.2.2).
        ("all", BIT, "y <= r xor b after 2 ns; r := a;", DELAY),
        ("all", BIT, "y <= reject 1 ns inertial r xor b after 2 ns; r := a;", DELAY),
    ];
    let mut failed = String::new();
    for (on, declarations, statements, why) in cases {
        let report = words(&design(on, declarations, statements));
        check_report(&report);
        let refusals = &report.units[0].refusals;
        let message = refusals.first().map(|r| (r.reason.word(), r.message.as_str()));
        let reason = if *why == DELAY { "delay" } else { "unsettled" };
        if !message.is_some_and(|(word, m)| word == reason && m.contains(why)) {
            let _ = writeln!(failed, "{statements}\n  {message:?}");
        }
    }
    assert!(failed.is_empty(), "{failed}");
    // What the settled value reads has to be in the list.
    let report = words(&design("b", "variable r : std_logic;", "y <= r and b; r := a;"));
    let r = &report.units[0].refusals[0];
    assert_eq!(r.reason.word(), "sensitivity", "{}", r.message);
}

/// The choice of an aggregate for a slice that moves can be outside it in another
/// run, and the number of its elements can be another one. Such a process has no
/// item in any case.
#[test]
fn aggregates_for_slices_with_early_bounds_are_refused() {
    let cases = [
        "w(r + 1 downto r) <= (1 => a, others => b);",
        "w(r + 1 downto r) <= (a, others => b);",
        "w(r + 1 downto r) <= (d(1 downto 0), others => b);",
        "w(r downto 0) <= (others => a);",
        "w(r downto 0) <= (a, others => b);",
        "w(r downto 0) <= (1 => a, 0 => b);",
        "w(d(r downto 0)'range) <= (1 => a, 0 => b);",
        "w(d(r + 1 downto r)'range) <= (others => a);",
        "for z in 0 to 1 loop w(r + z downto r) <= (1 => a, others => b); end loop;",
    ];
    for statement in cases {
        let text = design(
            "all",
            "variable r : integer range 0 to 3;",
            &format!("w <= d; {statement} r := i / 2;"),
        );
        let report = words(&text);
        check_report(&report);
        assert_eq!(report.units[0].refusals.len(), 1, "{statement}");
    }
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

/// A variable is named if the settled value of a driver depends on it, and no
/// other one.
#[test]
fn only_variables_of_settled_values_are_told() {
    let two = "variable r, q : std_logic;";
    let cases: &[(&str, &str, &[&str])] = &[
        (two, "if r = '1' then y <= q; else y <= q; end if; q := b; r := a;", &["q"]),
        // The same value of two variables: the driver has it from both.
        ("variable r, q, p : std_logic;",
            "if r = '1' then y <= q; else y <= p; end if; q := b; p := b; r := a;", &["q", "p"]),
        // The last condition chooses what is there without it.
        (two, "if en = '1' then y <= r; elsif q = '1' then y <= b; else y <= b; end if; q := a; r := c;", &["r"]),
        (two, "if q = '1' then y <= b; elsif en = '1' then y <= r; else y <= b; end if; q := a; r := c;", &["r", "q"]),
        // A condition that the run decides, and the value it excludes.
        (two, "if r = '1' then y <= a; else y <= q; end if; q := b; r := '1';", &["r"]),
        (two, "if r = '0' then y <= q; else y <= a; end if; q := b; r := '1';", &["r"]),
        ("variable r, q : boolean;", "s <= r and q; q := t; r := false;", &["r"]),
        ("variable r, q : boolean;", "s <= r and q; q := false; r := t;", &["q"]),
        ("variable r, q : boolean;", "s <= r or q; q := t; r := false;", &["r", "q"]),
        // One that only a dropped variable, or one without a driver, depends on.
        (two, "y <= r; z <= a; if q = '1' then n <= b; else n <= b; end if; r := b; q := a;", &["r"]),
        ("variable r, q, p : std_logic;", "p := q; y <= r; r := b; q := a;", &["r"]),
        // The elements that are not read, where the item has the one that is.
        ("variable r, q : std_logic; variable p : std_logic_vector(1 downto 0);",
            "y <= p(1); p := (1 => r, 0 => q); r := a; q := b;", &["p", "r"]),
        ("variable r, q : std_logic; variable p : pair;",
            "y <= p.f; p := (f => r, g => (others => q)); r := a; q := b;", &["p", "r"]),
        ("variable r, q : std_logic; variable p : pair;",
            "w <= p.g; p := (f => r, g => (others => q)); r := a; q := b;", &["p", "q"]),
        ("variable r, q : std_logic; variable p : pair;",
            "y <= p.f; p := (r, (others => q)); r := a; q := b;", &["p", "r", "q"]),
        ("variable r, q : std_logic; variable p, o : pair;",
            "y <= p.f; p := o; if en = '1' then o := (r, d); else o := (q, e); end if; r := a; q := b;",
            &["p", "o", "r", "q"]),
    ];
    let mut failed = String::new();
    for (declarations, statements, names) in cases {
        let report = words(&design("all", declarations, statements));
        check_report(&report);
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let mut found: Vec<&str> = (w.processes[0].early.iter())
            .map(|e| d.unit.objects[e.variable.index()].name.as_str())
            .collect();
        let mut names = names.to_vec();
        found.sort_unstable();
        names.sort_unstable();
        if found != names {
            let refused = w.refusals.first().map(|r| &r.message);
            let _ = writeln!(failed, "{statements}\n  {found:?}\n  {refused:?}");
        }
    }
    assert!(failed.is_empty(), "{failed}");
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
