//! The index ranges of values that their subtypes leave open (WS-9): those that
//! the stage finds for the result of an operation are those that the tool
//! computes by the bodies of the packages for static operands.
use super::{Counts, check_report, words};
use downto::SourceId;
use downto::api::{ElabRequest, Intrinsics, Session, WordLimits};
use downto::design::{self, DesignUnit, ExprId, IndexRange, Init, Known, TypeKind, Value};
use downto::word::{ExprKind, ItemKind, Outcome, WordUnit};
use std::fmt::Write as _;

/// Check that no index or slice is one of a choice whose subtype leaves the
/// index range open: its values can have different ones.
pub fn check(d: &DesignUnit, w: &WordUnit) {
    let is_choice = |mut x: ExprId| loop {
        let e = &w.exprs[x.index()];
        let TypeKind::Array { indexes, .. } = &w.ty(d, e.ty).kind else {
            return false;
        };
        if indexes.iter().all(|i| i.range != IndexRange::Open) {
            return false;
        }
        x = match &e.kind {
            ExprKind::Select { .. } | ExprKind::Case { .. } => return true,
            ExprKind::Design(design::ExprKind::Convert(y) | design::ExprKind::Qualify(y)) => *y,
            _ => return false,
        };
    };
    for e in &w.exprs {
        if let ExprKind::Design(
            design::ExprKind::Index { prefix, .. } | design::ExprKind::Slice { prefix, .. },
        ) = &e.kind
        {
            assert!(!is_choice(*prefix), "an index into {:?}", w.exprs[prefix.index()]);
        }
    }
}

/// The types of the operands with their elements and the package with their
/// numeric operations. In an operation `a` and `b` are vectors, `s` is an
/// element, `T` the type and `I` and `D` a distance, the second without its sign.
const TYPES: [(&str, &str, &str); 8] = [
    ("std_ulogic_vector", "std_ulogic", ""),
    ("bit_vector", "bit", ""),
    ("unsigned", "std_ulogic", "numeric_std"),
    ("signed", "std_ulogic", "numeric_std"),
    ("unsigned", "bit", "numeric_bit"),
    ("signed", "bit", "numeric_bit"),
    ("std_ulogic_vector", "std_ulogic", "numeric_std_unsigned"),
    ("bit_vector", "bit", "numeric_bit_unsigned"),
];

/// Of every type.
const LOGICAL: &str = "a and b|a nor b|s xor a|a nand s|s or b|a xnor b|not a|not (a or b)|\
    a sll I|a srl I|a rol I|a ror I|a & b|a & s|s & a|T'(s, s, s)|T'(7 => s, 9 => s, 8 => s)|\
    T'(4 downto 2 => s)|T'(3 downto 1 => a(a'left))|a(a'range)|minimum(a, a)|\
    (a and b) & (b or a)|(a & b) and (b & a)";

/// Of the numeric packages.
const NUMERIC: &str = "a + b|a - s|s + b|a + 1|1 - b|a * b|a * 2|3 * b|a / 2|a rem b|a mod 2|\
    minimum(a, b)|maximum(b, a)|minimum(a, 1)|maximum(2, b)|shift_left(a, D)|shift_right(a, D)|rotate_left(a, D)|\
    rotate_right(a, D)|a sla I|a sra I|resize(a, 9)|resize(a, 1)|resize(a, b)|\
    shift_right(a and b, D)|(a + b) * (a - b)";

/// Each operation on values of the type with the number `of`.
fn operations(of: usize, distance: i64) -> Vec<String> {
    let (name, element, package) = TYPES[of];
    let mut list: Vec<&str> = LOGICAL.split('|').collect();
    if !package.is_empty() {
        list.extend(NUMERIC.split('|'));
    }
    list.extend(match (name, package) {
        ("signed", _) => &["-a", "abs b", "to_signed(D, 4)", "to_signed(1, a)"][..],
        ("unsigned", _) => &["to_unsigned(D, 3)", "to_unsigned(1, b)"],
        ("std_ulogic_vector", "") => &[
            "to_stdulogicvector(to_bitvector(a))",
            "to_x01(to_bitvector(a))",
            "std_ulogic_vector(ieee.numeric_std.unsigned(a and b))",
        ],
        ("bit_vector", "") => &[
            "to_bitvector(to_stdulogicvector(a))",
            "bit_vector(ieee.numeric_bit.signed(a and b))",
        ],
        ("std_ulogic_vector", _) => &["to_stdulogicvector(D, 3)", "to_stdulogicvector(1, b)"],
        _ => &["to_bitvector(D, 3)", "to_bitvector(1, b)"],
    });
    if element == "std_ulogic" {
        list.extend(["to_x01(a)", "to_x01z(a)", "to_ux01(a)", "to_01(a)"]);
    }
    let list = list.into_iter().map(|o| {
        o.replace('T', name)
            .replace('I', &format!("({distance})"))
            .replace('D', &distance.abs().to_string())
    });
    list.collect()
}

/// A design in which each operation stands once with signals and once with
/// constants, and how many there are.
fn design(of: usize, ranges: [&str; 2], distance: i64) -> (String, usize) {
    let (name, element, package) = TYPES[of];
    let list = operations(of, distance);
    let uses = match package {
        "" => String::new(),
        p => format!("use ieee.{p}.all;\n"),
    };
    let uses = format!("library ieee;\nuse ieee.std_logic_1164.all;\n{uses}");
    let [a, b] = ranges;
    let size = list.len();
    let mut text = format!(
        "{uses}package p is\nfunction ends(d : {name}) return integer;\nend package;\n\
         package body p is\nfunction ends(d : {name}) return integer is\nbegin\n\
         if d'ascending then\nreturn 10000 + 100 * d'left + d'right;\nend if;\n\
         return 100 * d'left + d'right;\nend function;\nend package body;\n\
         {uses}use work.p.all;\npackage known is\n\
         constant a : {name}({a}) := (others => '1');\n\
         constant b : {name}({b}) := (others => '1');\nconstant s : {element} := '0';\n"
    );
    for (i, o) in list.iter().enumerate() {
        let _ = writeln!(text, "constant k{i} : integer := ends({o});");
    }
    let _ = write!(
        text,
        "end package;\n{uses}use work.p.all;\nentity top is\n\
         port (a : in {name}({a}); b : in {name}({b}); s : in {element};\n\
         x, y : out integer_vector(0 to {}));\nend entity;\n\
         architecture rtl of top is\nbegin\n",
        size - 1
    );
    for (i, o) in list.iter().enumerate() {
        let _ = writeln!(text, "x({i}) <= ends({o});\ny({i}) <= work.known.k{i};");
    }
    text.push_str("end architecture;\n");
    (text, size)
}

/// The value that each item assigns.
fn assigned(d: &DesignUnit, w: &WordUnit) -> Vec<i64> {
    let list = w.processes.iter().map(|p| match &p.outcome {
        Outcome::Items(l) => l[0],
        Outcome::Refused(r) => panic!("{}", w.refusals[r.index()].message),
    });
    let value = |i: downto::word::ItemId| match &w.items[i.index()].kind {
        ItemKind::Assign { data } => match &w.exprs[data.index()].kind {
            ExprKind::Design(design::ExprKind::Value(Value::Integer(i))) => *i,
            ExprKind::Design(design::ExprKind::Global(g)) => match &d.unit.globals[g.index()].init {
                Some(Init::Value(Known::Known(Value::Integer(i)))) => *i,
                i => panic!("{i:?}"),
            },
            k => panic!("{k:?}"),
        },
        k => panic!("{k:?}"),
    };
    list.map(value).collect()
}

#[test]
fn operations_have_the_index_ranges_of_their_bodies() {
    let ranges = [["5 downto 3", "0 to 2"], ["2 to 4", "2 to 4"], ["0 downto 0", "7 to 7"]];
    for (of, (name, _, package)) in TYPES.iter().enumerate() {
        for range in ranges {
            for distance in [0, 1, -2] {
                let (text, size) = design(of, range, distance);
                let mut s = Session::default();
                s.set_intrinsics(Intrinsics::Off);
                s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
                let report = (s.word(&ElabRequest::new("work", "top"), WordLimits::default())).unwrap();
                assert_eq!(check_report(&report), Counts::from([("items", 2 * size)]), "{:?}\n{text}", report.diagnostics);
                let list = assigned(&report.design.units[0], &report.units[0]);
                for (o, pair) in operations(of, distance).iter().zip(list.chunks(2)) {
                    assert_eq!(pair[0], pair[1], "{o} of {name}, {package}, {range:?}");
                }
            }
        }
    }
}

/// What the results of a function with two index ranges have in common is
/// their length. What depends on more is refused, in every place.
#[test]
fn results_with_two_index_ranges_are_taken_by_position() {
    let uses = [
        ("bit_vector(3 downto 0)", "f(c, a)", true),
        ("bit_vector(1 to 4)", "f(c, a) and a", true),
        ("bit_vector(1 to 4)", "not f(c, a)", true),
        ("bit_vector(1 to 5)", "f(c, a) & c", true),
        ("bit_vector(1 to 4)", "f(c, f(c, a))", true),
        ("bit_vector(1 to 4)", "f(c, a) sll 1", true),
        ("integer", "f(c, a)'length", true),
        ("boolean", "f(c, a) = a", true),
        ("boolean", "f(c, a) < f(not c, a)", true),
        ("bit", "xor f(c, a)", true),
        ("bit", "last(f(c, a) & c)", true),
        ("bit", "f(c, a)(1)", false),
        ("bit_vector(1 to 2)", "f(c, a)(1 to 2)", false),
        ("integer", "f(c, a)'left", false),
        ("boolean", "f(c, a)'ascending", false),
        ("bit", "last(f(c, a))", false),
        ("bit", "last(not f(c, a))", false),
        ("bit", "last(f(c, a) and a)", false),
        ("bit", "last(f(c, a) rol 1)", false),
        ("bit", "last(minimum(a, f(c, a)))", false),
    ];
    for (ty, e, is_lowered) in uses {
        let text = format!(
            "entity top is port (a : in bit_vector(3 downto 0); c : in bit; y : out {ty}); end entity;\n\
             architecture rtl of top is\n\
             function f(c : bit; d : bit_vector(3 downto 0)) return bit_vector is\n\
             constant e : bit_vector(0 to 3) := d;\nbegin\n\
             if c = '1' then return d; end if;\nreturn e;\nend function;\n\
             function last(d : bit_vector) return bit is\nbegin\nreturn d(d'right);\nend function;\n\
             begin\ny <= {e};\nend architecture;\n"
        );
        let report = words(&text);
        let word = if is_lowered { "items" } else { "unknown" };
        assert_eq!(check_report(&report), Counts::from([(word, 1)]), "{e}: {:?}", report.diagnostics.last());
        if !is_lowered {
            let message = &report.units[0].refusals[0].message;
            assert!(message.contains("different index ranges"), "{e}: {message}");
        }
    }
}

/// Chains of operations that leave the index range open are as long as the
/// source has them. Each is looked at once, on a small stack.
#[test]
fn long_chains_take_linear_work_and_no_stack() {
    let design = |n: usize| {
        let chain = vec!["f(c, a)"; n].join(" xor ");
        format!(
            "entity top is port (a : in bit_vector(3 downto 0); c : in bit; y : out bit_vector(3 downto 0);\n\
             z : out bit); end entity;\narchitecture rtl of top is\n\
             function f(c : bit; d : bit_vector) return bit_vector is\n\
             constant e : bit_vector(1 to d'length) := d;\nbegin\n\
             if c = '1' then return d; end if;\nreturn e;\nend function;\n\
             function r(d : bit_vector) return bit is\nvariable v : bit := '0';\nbegin\n\
             for i in d'range loop v := v xor d(i); end loop;\nreturn v;\nend function;\n\
             begin\ny <= {chain};\nz <= r(a{});\nend architecture;\n",
            " xor a".repeat(n)
        )
    };
    let work = move |n: usize| {
        let report = words(&design(n));
        assert_eq!(check_report(&report), Counts::from([("items", 2)]), "{:?}", report.diagnostics);
        report.units[0].exprs.len()
    };
    let small = std::thread::Builder::new().stack_size(2 << 20);
    let n = if cfg!(debug_assertions) { 250 } else { 4_000 };
    let (one, two) = small.spawn(move || (work(n), work(2 * n))).unwrap().join().unwrap();
    assert!(two <= 2 * one + 10, "{one} and {two}");
}
