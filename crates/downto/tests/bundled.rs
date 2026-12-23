//! The work a process does on the bundled libraries, counted from a cold
//! start. Every session of a process shares the parse and the lowering of
//! each bundled file, so what one session computes depends on the sessions
//! before it: this file runs in a process of its own, as one test.
use downto::SourceId;
use downto::api::{Executions, Intrinsics, Session};

/// A design that names NUMERIC_STD and, in `c`, calls TO_UNSIGNED.
fn design(call: bool) -> String {
    let constant = if call {
        "  constant c : unsigned(7 downto 0) := to_unsigned(7, 8);\n"
    } else {
        ""
    };
    format!(
        "library ieee;\nuse ieee.numeric_std.all;\nentity e is\nend entity;\n\
         architecture rtl of e is\n{constant}begin\nend architecture;\n"
    )
}

fn computed(call: bool, intrinsics: Intrinsics) -> Executions {
    let mut s = Session::default();
    s.set_intrinsics(intrinsics);
    s.set_file(SourceId(1), "e.vhd", "work", design(call));
    let report = s.eval(false);
    assert!(report.exprs.types.diagnostics.is_empty());
    s.take_bundled_computations()
}

fn counts(pairs: &[(&'static str, usize)]) -> Executions {
    pairs.iter().copied().collect()
}

/// A design that names NUMERIC_STD parses, indexes and lowers the four
/// bundled files it reaches (STANDARD, TEXTIO, STD_LOGIC_1164 and
/// NUMERIC_STD), each unit once, and no package body. A call answered by
/// an intrinsic adds nothing; a call whose body runs parses the file of the
/// package body and lowers that unit and the one body the call reaches.
/// A later session computes none of these again.
#[test]
fn bundled_files_are_analysed_once_and_only_where_reached() {
    let files = |n| {
        counts(&[
            ("bundled AST ids", n),
            ("bundled parse", n),
            ("bundled unit lowering", n),
            ("bundled units", n),
        ])
    };
    assert_eq!(computed(false, Intrinsics::On), files(4));
    assert_eq!(computed(true, Intrinsics::On), counts(&[]));
    let mut body = files(1);
    body.insert("bundled body lowering", 1);
    assert_eq!(computed(true, Intrinsics::Off), body);
    assert_eq!(computed(true, Intrinsics::Off), counts(&[]));
    assert_eq!(computed(false, Intrinsics::On), counts(&[]));
}
