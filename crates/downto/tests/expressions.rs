use downto::{Session, SourceId, binding::Bindings};
const A: SourceId = SourceId(0);
const B: SourceId = SourceId(1);
fn check(decls: &str) -> Bindings {
    let mut s = Session::default();
    s.set_source(A, format!("package p is {decls} end;"));
    s.bind(&[(A, "work")]).unwrap()
}
fn codes(b: &Bindings) -> Vec<&'static str> {
    b.diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn nested_context_selects_inner_overload() {
    let b = check(
        "type T is range 0 to 9; function f(x:integer) return T; function f(x:integer) return integer; function g(x:T) return integer; constant n:integer:=g(f(1)+2*3);",
    );
    assert!(b.diagnostics.is_empty(), "{:?}", b.diagnostics);
    use downto::binding::Resolution::*;
    let choices = &b.expressions[0].decisions;
    assert_eq!(
        choices.iter().map(|d| d.resolution).collect::<Vec<_>>(),
        [
            Literal, Call, Literal, Literal, Arithmetic, Arithmetic, Call
        ]
    );
    assert_eq!(choices[1].base, choices[5].base);
    let code = b.text(A).unwrap();
    assert_eq!(
        b.definition_at(A, code.rfind("f(").unwrap())
            .unwrap()
            .range
            .start,
        code.find("f(").unwrap()
    );
}
#[test]
fn conversions_are_explicit() {
    let b = check(
        "type T is range 0 to 9; constant n:T:=2; constant x:integer:=integer(n)+1; constant y:T:=T(x); constant z:T:=n+x;",
    );
    assert_eq!(codes(&b), ["DT0302"]);
    let code = b.text(A).unwrap();
    assert_eq!(
        b.definition_at(A, code.find("T(x)").unwrap())
            .unwrap()
            .range
            .start,
        code.find("T is").unwrap()
    );
}
#[test]
fn local_homograph_only_hides_same_profile() {
    let mut s = Session::default();
    let defs = "package defs is type T is range 0 to 7; function f(x:T) return T; function f(x:integer) return T; end;";
    let user = "use work.defs.all; entity cpu is subtype S is integer; function f(x:S) return T; constant n:T:=2; constant m:T:=f(n); constant j:integer:=2; constant k:T:=f(j); end;";
    s.set_source(A, user);
    s.set_source(B, defs);
    let files = [(A, "work"), (B, "work")];
    let b = s.bind(&files).unwrap();
    assert!(b.diagnostics.is_empty(), "{:?}", b.diagnostics);
    assert_eq!(
        b.definition_at(A, user.find("f(n)").unwrap())
            .unwrap()
            .source,
        B
    );
    assert_eq!(
        b.definition_at(A, user.find("f(j)").unwrap())
            .unwrap()
            .source,
        A
    );
    s.set_source(B, defs.replace("function f(x:T) return T;", ""));
    assert_eq!(codes(&s.bind(&files).unwrap()), ["DT0302"]);
    s.set_source(B, defs);
    assert_eq!(b, s.bind(&files).unwrap());
}

#[test]
fn arithmetic_order_and_vhdl_signs() {
    use downto::{DeclKind, ExprKind, Kind, Source, parse};
    let text = "package p is constant n:integer:=-2*3**2+4/2 mod 2 rem 1; end;";
    let parsed = parse(Source { id: A, text });
    assert!(parsed.diagnostics.is_empty());
    let DeclKind::Constant { initializer, .. } = &parsed.units[0].declarations[0].kind else {
        panic!()
    };
    let ops: Vec<_> = initializer
        .nodes
        .iter()
        .filter_map(|n| match n.kind {
            ExprKind::Unary { op, .. } | ExprKind::Binary { op, .. } => {
                Some((op, &text[n.span.range.clone()]))
            }
            _ => None,
        })
        .collect();
    use Kind::*;
    assert_eq!(
        ops,
        [
            (Power, "3**2"),
            (Star, "2*3**2"),
            (Minus, "-2*3**2"),
            (Slash, "4/2"),
            (Mod, "4/2 mod 2"),
            (Rem, "4/2 mod 2 rem 1"),
            (Plus, "-2*3**2+4/2 mod 2 rem 1")
        ]
    );
    for (bad, code) in [
        ("2**3**4", "DT0106"),
        ("1 + -2", "DT0106"),
        ("abs abs 1", "DT0106"),
        ("-2 ** 2 ** 2", "DT0106"),
        ("()", "DT0101"),
        ("1 *", "DT0101"),
        ("3 / / 2", "DT0101"),
    ] {
        assert_eq!(
            codes(&check(&format!("constant n:integer:={bad};"))),
            [code],
            "{bad}"
        );
    }
}
#[test]
fn ambiguous_conversion_has_no_invented_target() {
    let b = check(
        "type T is range 0 to 7; function f return T; function f return integer; constant n:integer:=integer(f);",
    );
    assert_eq!(codes(&b), ["DT0305"]);
    assert!(
        b.definition_at(A, b.text(A).unwrap().rfind("f)").unwrap())
            .is_none()
    );
}
#[test]
fn nested_index_and_array_rejections() {
    let b = check(
        "type T is range 0 to 7; type V is array (0 to 2) of T; function values return V; function f(x:T) return integer; constant n:integer:=f(values((1))); constant m:integer:=f(values(-1)); constant z:integer:=integer(values); constant w:V:=values+values;",
    );
    assert_eq!(codes(&b), ["DT0304", "DT0302", "DT0302"]);
    let text = b.text(A).unwrap();
    assert_eq!(
        b.definition_at(A, text.find("values((").unwrap())
            .unwrap()
            .range
            .start,
        text.find("values return").unwrap()
    );
}
#[test]
fn arithmetic_preserves_integer_identity() {
    let b = check(
        "type T is range -9 to 9; constant n:T:=2; constant x:T:=abs n + n**2 - (3 rem 2) * n; constant y:integer:=integer(n) mod 2; constant z:T:=n**n;",
    );
    assert_eq!(codes(&b), ["DT0302"]);
    assert_eq!(
        b.expressions[1].resolution,
        Some(downto::binding::Resolution::Arithmetic)
    );
    let b =
        check("constant x:integer:=-9223372036854775808; constant y:integer:=9223372036854775808;");
    assert_eq!(codes(&b), ["DT0103"]);
}
#[test]
fn long_chains_and_nesting_recovery() {
    let chain = "1+".repeat(10000);
    assert!(
        check(&format!("constant n:integer:={chain}1;"))
            .diagnostics
            .is_empty()
    );
    let mut s = Session::default();
    s.set_source(
        A,
        format!(
            "package p is constant n:integer:={}1{}; end; entity good is end;",
            "(".repeat(5000),
            ")".repeat(5000)
        ),
    );
    let file = s.analyze(A).unwrap();
    assert_eq!(file.diagnostics()[0].code, "DT0104");
    assert_eq!(file.diagnostics().len(), 1);
    assert_eq!(file.units().last().unwrap().name, "good");
}

#[test]
fn independent_operand_errors_survive_recovery() {
    let b = check("constant v:integer:=1; constant n:integer:=v(1)+v(2);");
    assert_eq!(codes(&b), ["DT0302", "DT0302"]);
}

#[test]
fn signed_minimum_does_not_bypass_constraints() {
    let b = check(
        "subtype S is integer range 0 to 3; type V is array (0 to 3) of integer; function data return V; constant n:S:=-(-9223372036854775808); constant m:integer:=data(-(-9223372036854775808));",
    );
    assert_eq!(codes(&b), ["DT0304", "DT0304"]);
}

#[test]
fn integer_literal_forms() {
    let b = check(
        "type T is range 0 to 1E3; constant a:T:=1_0e2; constant b:integer:=2E+1*0e99; constant c:T:=1e4;",
    );
    assert_eq!(codes(&b), ["DT0304"]);
    for (bad, code) in [
        ("1.5", "DT0105"),
        ("2.0e3", "DT0105"),
        ("1e19", "DT0103"),
        ("99e9999999999", "DT0103"),
    ] {
        assert_eq!(
            codes(&check(&format!("constant n:integer:={bad};"))),
            [code],
            "{bad}"
        );
    }
}
