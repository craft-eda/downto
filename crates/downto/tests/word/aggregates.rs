//! Aggregates that are assigned to slices with bounds that depend on a loop
//! parameter or on the parameter of a subprogram (WS-9). Written out by hand the
//! bounds are static, and the design gives the aggregates their index ranges. The
//! items have to be the same.
use super::{check_report, words, Counts};
use downto::api::WordReport;
use downto::design::{self, Choice, DesignUnit, ExprId, IndexRange, TypeId, TypeKind};
use downto::word::{ExprKind, ItemKind, WordUnit};

/// The subtype `t` with its index ranges.
fn subtype(d: &DesignUnit, w: &WordUnit, t: TypeId) -> String {
    match &w.ty(d, t).kind {
        TypeKind::Array { indexes, element } => {
            let ranges: Vec<&IndexRange> = indexes.iter().map(|i| &i.range).collect();
            format!("{ranges:?} of {}", subtype(d, w, *element))
        }
        TypeKind::Record { fields } => {
            let list: Vec<String> = fields.iter().map(|f| subtype(d, w, f.ty)).collect();
            format!("record {}", list.join(", "))
        }
        _ => "scalar".to_owned(),
    }
}

/// The value `x` as a tree, with the subtype of each array and record in it.
fn tree(d: &DesignUnit, w: &WordUnit, x: ExprId) -> String {
    let e = &w.exprs[x.index()];
    let own = match &e.kind {
        ExprKind::Design(design::ExprKind::Aggregate(list)) => {
            let choices: Vec<&[Choice]> = list.iter().map(|a| a.choices.as_slice()).collect();
            format!("aggregate {choices:?}")
        }
        ExprKind::Design(k @ (design::ExprKind::Value(_) | design::ExprKind::Object(_))) => format!("{k:?}"),
        ExprKind::Design(design::ExprKind::Slice { range, .. }) => format!("slice {range:?}"),
        ExprKind::Design(design::ExprKind::Field { field, .. }) => format!("field {field}"),
        ExprKind::Design(design::ExprKind::Call(c)) => format!("{:?}", c.callee),
        k => format!("{k:?}").chars().take_while(|c| *c != '(' && *c != '{').collect(),
    };
    let mut below = Vec::new();
    e.kind.operands(&mut below);
    let below: Vec<String> = below.iter().map(|x| tree(d, w, *x)).collect();
    format!("{own} : {} [{}]", subtype(d, w, e.ty), below.join("; "))
}

/// The items of the root with what they assign.
fn items(report: &WordReport) -> Vec<String> {
    let (d, w) = (&report.design.units[0], &report.units[0]);
    let of = |i: &downto::word::Item| match &i.kind {
        ItemKind::Assign { data } => format!("{:?} <= {}", i.target.part, tree(d, w, *data)),
        k => panic!("{k:?}"),
    };
    w.items.iter().map(of).collect()
}

/// A design whose process has the statements `body`, where `u` is an object of the
/// type `ty` and `q` one that gets its value.
fn design(ty: &str, body: &str) -> String {
    format!(
        "package p is\n\
         subtype falling is integer range 9 downto 0;\n\
         type down is array (falling range <>) of bit;\n\
         type words is array (natural range <>) of bit_vector(1 downto 0);\n\
         type open_words is array (natural range <>) of bit_vector;\n\
         type rec is record f : bit_vector(1 downto 0); g : bit; end record;\n\
         type recs is array (natural range <>) of rec;\n\
         type open_rec is record f : bit_vector; g : bit; end record;\n\
         type open_recs is array (natural range <>) of open_rec;\n\
         subtype part is natural range 4 downto 3;\n\
         constant c : bit_vector(4 downto 3) := \"00\";\n\
         constant r : bit_vector(3 to 4) := \"00\";\n\
         end package;\n\
         use work.p.all;\n\
         entity top is port (d : in bit_vector(7 downto 0); a, b : in bit; n : in natural range 0 to 7; q : out {ty}); end entity;\n\
         architecture rtl of top is\n\
         function f(x : bit) return bit is\nvariable v : bit_vector(3 downto 0);\nbegin\n\
         for i in 0 to 1 loop\nv(2 * i + 1 downto 2 * i) := (1 => x, 0 => not x);\nend loop;\n\
         if x = '1' then return v(3); end if;\nreturn v(0);\nend function;\n\
         begin\nprocess (all)\nvariable u : {ty};\nbegin\n{body}q <= u;\n\
         end process;\nend architecture;\n"
    )
}

/// Each form of an aggregate in each form of a slice has the items of the same
/// assignments written out. A form with only literals is a value where the slice
/// is static, so each has a name.
#[test]
fn aggregates_in_a_loop_have_the_ranges_of_the_ones_written_out() {
    // `L` stands for the range of the slice and `K` for the loop parameter.
    let vector = [
        "(others => a)",
        "(others => a and b)",
        "(a, b)",
        "(a, others => b)",
        "(1 => a, 0 => b)",
        "(6 => a, 7 => b)",
        "((0 => b, 1 => a))",
        "(0 | 1 => a)",
        "(0 => a, 1 => d(K))",
        "(L => a)",
        "(others => f(d(K)))",
        "(1 => f(d(K)), 0 => f(f(a)))",
    ];
    let parts = [
        "(L => d(1 downto 0))",
        "(d(1 downto 1), b)",
        "(d(0 downto 0), others => b)",
    ];
    let words_of = [
        "(others => (others => a))",
        "(others => (1 => a, 0 => b))",
        "((1 => '1', 0 => '0'), (1 => '0', 0 => a))",
        "((0 => a, others => b), (b, a))",
        "(1 => (others => a), 0 => d(1 downto 0))",
        "(L => (0 => a, 1 => b))",
    ];
    let records = [
        "(others => ((others => a), b))",
        "(others => (g => a, f => (0 => a, 1 => b)))",
        "((f => (a, others => b), g => '1'), (f => \"10\", g => a))",
        "(1 => ((1 => '0', 0 => '1'), a), 0 => (d(1 downto 0), b))",
    ];
    let forms: [(&str, &[&str]); 11] = [
        ("bit_vector(7 downto 0)", &vector),
        ("bit_vector(7 downto 0)", &parts),
        ("bit_vector(0 to 7)", &vector),
        ("down(7 downto 0)", &vector),
        ("words(7 downto 0)", &words_of),
        ("words(0 to 7)", &words_of),
        ("open_words(7 downto 0)(1 downto 0)", &words_of),
        ("open_words(0 to 7)(0 to 1)", &words_of),
        ("recs(7 downto 0)", &records),
        ("recs(0 to 7)", &records),
        ("open_recs(7 downto 0)(f(1 downto 0))", &records),
    ];
    for (ty, list) in forms {
        for form in list {
            let one = |low: &str, high: &str, k: &str| {
                let slice = match ty.contains("(0 to 7)") {
                    true => format!("{low} to {high}"),
                    false => format!("{high} downto {low}"),
                };
                (form.replace('L', &slice).replace('K', k), slice)
            };
            let assign = |(value, slice): (String, String)| format!("u({slice}) := {value};\n");
            let by_hand = [3, 2, 1, 0].map(|k| {
                assign(one(
                    &(2 * k).to_string(),
                    &(2 * k + 1).to_string(),
                    &k.to_string(),
                ))
            });
            let by_hand = words(&design(ty, &by_hand.concat()));
            let (value, slice) = one("2 * k", "2 * k + 1", "k");
            let of_slice = format!("u({slice})'range");
            let lowered = Counts::from([("items", 1)]);
            assert_eq!(check_report(&by_hand), lowered, "{ty} {form}");
            for slice in [slice, of_slice] {
                let pass = assign((value.clone(), slice));
                let text = design(ty, &format!("for k in 3 downto 0 loop\n{pass}end loop;\n"));
                let looped = words(&text);
                assert_eq!(check_report(&looped), lowered, "{pass} {:?}", looped.diagnostics);
                assert_eq!(items(&looped), items(&by_hand), "{ty} {pass}");
            }
        }
    }
}

/// The same for other targets and values: `K` stands for the loop parameter in
/// the loop, and for its value in the ones written out.
#[test]
fn aggregates_in_other_assignments_have_the_ranges_of_the_ones_written_out() {
    let forms = [
        // A choice that is an expression, with one element.
        ("bit_vector(7 downto 0)", "u(K downto K) := (K => a);\n"),
        // A slice of a slice, and one of an element.
        (
            "bit_vector(7 downto 0)",
            "u(7 downto K)(K + 2 downto K) := (a, others => b);\n",
        ),
        (
            "words(0 to 7)",
            "u(K) := d(1 downto 0);\nu(K + 4) := d(3 downto 2);\n\
             u(K)(1 downto K / 2) := (others => a);\nu(K + 4)(K mod 2 downto 0) := (others => b);\n",
        ),
        // A slice of an element at an index that is not static.
        (
            "words(7 downto 0)",
            "if K = 0 then\nu := (others => d(1 downto 0));\nend if;\n\
             u(n)(K / 2 downto 0) := (others => a);\nu(n)(1 downto K / 2) := (1 => b, others => a);\n",
        ),
        // A slice without elements in the first iteration.
        (
            "bit_vector(0 to 7)",
            "u(0 to K - 1) := (others => a);\nu(K to 7) := (K to 7 => d(K));\n",
        ),
        // Several values, and a loop in the loop.
        (
            "bit_vector(7 downto 0)",
            "u(2 * K + 1 downto 2 * K) := (others => a) when d(K) = '1' else (1 => a, 0 => b);\n",
        ),
        (
            "bit_vector(7 downto 0)",
            "with d(K) select u(2 * K + 1 downto 2 * K) := (a, b) when '1', (others => b) when others;\n",
        ),
        (
            "bit_vector(7 downto 0)",
            "for j in 0 to 1 loop\nu(2 * K + j downto 2 * K) := (b, others => a);\nend loop;\n",
        ),
    ];
    compare(&forms);
}

/// A slice with static bounds of a slice that moves with the loop keeps them, and
/// so does what has its index range from it.
#[test]
fn a_static_slice_of_a_moving_one_gives_an_aggregate_its_range() {
    let vector = [
        "u(K + 4 downto K)(4 downto 3) := (4 => a, 3 => b);\n",
        "u(K + 4 downto K)(4 downto 3) := (3 => a, 4 => b);\n",
        "u(K + 4 downto K)(4 downto 3) := (others => a);\n",
        "u(K + 4 downto K)(4 downto 3) := (4 => a, others => d(K));\n",
        "u(K + 4 downto K)(4 downto 3) := (a, b);\n",
        "u(K + 4 downto K)(4 downto 3) := (4 downto 3 => d(K));\n",
        // The range as a subtype, and as an attribute.
        "u(K + 4 downto K)(natural range 4 downto 3) := (4 => a, 3 => b);\n",
        "u(K + 4 downto K)(part) := (4 => a, 3 => b);\n",
        "u(K + 4 downto K)(c'range) := (4 => a, 3 => b);\n",
        "u(K + 4 downto K)(r'reverse_range) := (4 => a, 3 => b);\n",
        // More slices.
        "u(7 downto K)(K + 4 downto K)(4 downto 3) := (4 => a, 3 => b);\n",
        "u(7 downto 0)(K + 4 downto K)(4 downto 3)(4 downto 3) := (4 => a, 3 => b);\n",
        "u(K + 4 downto K)(4 downto 3) := (4 => a, 3 => b) when d(K) = '1' else (others => b);\n",
    ];
    let words_of = [
        "u(K + 1 downto K)(K)(1 downto 0) := (1 => a, 0 => b);\n",
        "u(n)(K / 2 downto 0)(0 downto 0) := (0 => d(K));\n",
        "u(K + 4 downto K)(4 downto 3) := (4 => d(1 downto 0), 3 => (1 => a, 0 => b));\n",
        "u(K + 4 downto K)(4 downto 3) := (others => (1 => a, others => b));\n",
        "u(K + 4 downto K)(4 downto 3)(3)(1 downto 0) := (1 => a, 0 => b);\n",
    ];
    let records = [
        "u(K + 4 downto K)(4 downto 3) := (4 => (f => (1 => a, 0 => b), g => a), 3 => (d(1 downto 0), b));\n",
        "u(K + 4 downto K)(4 downto 3)(4).f := (1 => a, 0 => b);\n",
        "u(K + 4 downto K)(4).f(1 downto 0) := (1 => a, 0 => b);\n",
    ];
    let lists: [(&str, &str, &[&str]); 5] = [
        ("bit_vector(7 downto 0)", "d", &vector),
        ("words(7 downto 0)", "(others => d(1 downto 0))", &words_of),
        ("open_words(7 downto 0)(1 downto 0)", "(others => d(1 downto 0))", &words_of),
        ("recs(7 downto 0)", "(others => (d(1 downto 0), a))", &records),
        ("open_recs(7 downto 0)(f(1 downto 0))", "(others => (d(1 downto 0), a))", &records),
    ];
    for (ty, all, list) in lists {
        for form in list {
            compare(&[(ty, &format!("if K = 0 then\nu := {all};\nend if;\n{form}"))]);
        }
    }
}

/// An aggregate for a null slice is a null array, whose choices are not checked
/// (LRM 9.3.3.3). Its elements are evaluated.
#[test]
fn the_choices_of_an_aggregate_for_a_null_slice_are_not_checked() {
    let forms = [
        "u(K - 1 downto 0) := (0 => a, others => b);\n",
        "u(K - 1 downto 0) := (a, others => b);\n",
        "u(K - 1 downto 0) := (0 downto 0 => a, others => b);\n",
        "u(K - 1 downto 0) := (d(0 downto 0), others => b);\n",
        "u(K + 3 downto K)(K + 2 downto 3) := (3 => a, others => b);\n",
    ];
    for form in forms {
        compare(&[(
            "bit_vector(7 downto 0)",
            &format!("if K = 0 then\nu := d;\nend if;\n{form}"),
        )]);
    }
}

/// Each form in a loop has the items of the same form written out.
fn compare(forms: &[(&str, &str)]) {
    for (ty, pass) in forms {
        let in_loop = format!("for k in 0 to 3 loop\n{}end loop;\n", pass.replace('K', "k"));
        let by_hand: String = (0..4).map(|k| pass.replace('K', &k.to_string())).collect();
        let (looped, by_hand) = (words(&design(ty, &in_loop)), words(&design(ty, &by_hand)));
        for report in [&looped, &by_hand] {
            let lowered = Counts::from([("items", 1)]);
            assert_eq!(check_report(report), lowered, "{pass} {:?}", report.diagnostics);
        }
        assert_eq!(items(&looped), items(&by_hand), "{ty} {pass}");
    }
}
