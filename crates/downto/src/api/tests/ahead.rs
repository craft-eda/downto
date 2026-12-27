//! Evaluating declarations ahead against evaluating each where it is read.
use super::Session;
use crate::base::SourceId;
use crate::elab::ElabRequest;
use crate::eval::AHEAD_OFF;
use std::fmt::Write as _;

/// An architecture with a chain of constants, long enough to be evaluated ahead,
/// that name declarations with a failure or a warning: some of them read,
/// others in an operand left out or in the prefix of an attribute alone.
/// Package instances read the chain from its end.
fn chain(seed: u64) -> String {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut pick = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize % n
    };
    let mut out = String::from(
        "entity top is generic (g : integer := 2); end entity;
architecture a of top is
function fb(b : boolean) return integer is begin if b then return 1; end if; return 0; end function;
function warn(x : integer) return integer is begin assert x = 0 report \"seen\" severity error; return x; end function;
constant c0 : integer := g;
constant b0 : integer := warn(5);
constant v0 : bit_vector(0 to 1) := \"000\";
",
    );
    let links = 10 + pick(12);
    for i in 1..=links {
        let bad = pick(i);
        let read = [
            format!("fb(g = 0 and b{bad} = 1)"),
            format!("fb(false and b{bad} = 1)"),
            format!("fb(g = 2 or b{bad} = 1)"),
            format!("fb(g = 2 and b{bad} = 1)"),
            format!("v{bad}'length"),
            format!("fb(v{bad} = \"01\")"),
            "1".to_owned(),
            "1".to_owned(),
        ];
        let _ = writeln!(
            out,
            "constant c{i} : integer := c{} + {};",
            i - 1,
            read[pick(8)]
        );
        let value = [
            format!("warn({i})"),
            format!("b{bad} + 1"),
            format!("fb(g = 0 and b{bad} = 1) + warn({i})"),
            format!("c{} + warn(1)", i - 1),
            format!("v{bad}'length"),
        ];
        let range = ["", " range 0 to 3"][pick(2)];
        let _ = writeln!(out, "constant b{i} : integer{range} := {};", value[pick(5)]);
        let bits = ["\"000\"", "\"01\"", "(others => '0')"][pick(3)];
        let _ = writeln!(out, "constant v{i} : bit_vector(0 to 1) := {bits};");
    }
    for (u, last) in [links, links - pick(9)].into_iter().enumerate() {
        let _ = writeln!(
            out,
            "package gp{u} is generic (k : integer); constant z : integer := k + c{last};
package inner is generic (m : integer); end package;
package ii is new inner generic map (z + fb(g = 0 and b{last} = 1)); end package;
package u{u} is new gp{u} generic map (k => 2);"
        );
    }
    out + "begin end architecture;\n"
}

/// What the stages up to the design say of `text`.
fn found(text: &str, off: bool) -> String {
    AHEAD_OFF.set(off);
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text.to_owned());
    s.count_steps();
    let root = ElabRequest::new("work", "top");
    let eval = s.eval(false);
    let elab = s.elab(&root).expect("a root");
    let design = s.design(&root).expect("a root");
    let ahead = s.take_steps().contains_key("declaration evaluated ahead");
    AHEAD_OFF.set(false);
    assert_eq!(ahead, !off, "{text}");
    format!(
        "{:#?}\n{:#?}\n{}\n{:#?}",
        eval.exprs.types.diagnostics,
        elab.diagnostics,
        crate::dump::elab(&elab),
        design.diagnostics
    )
}

/// Evaluating declarations ahead changes no report: a declaration that
/// nothing reads says nothing where it is only named.
#[test]
fn what_is_evaluated_ahead_reports_where_it_is_read() {
    let sources = if cfg!(debug_assertions) { 60 } else { 600 };
    for seed in 1..=sources {
        let text = chain(seed);
        let (ahead, plain) = (found(&text, false), found(&text, true));
        assert!(ahead == plain, "{seed}:\n{text}\n{ahead}\n--\n{plain}");
    }
}
