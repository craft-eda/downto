use downto::{Session, SourceId};
const A: SourceId = SourceId(0);
const B: SourceId = SourceId(1);

#[test]
fn nominal_identity_and_subtype_edit() {
    let mut s = Session::default();
    let user = "use work.defs.all; entity e is constant x:Small:=v; end;";
    let defs = "package defs is type T is range 0 to 7; type U is range 0 to 7; subtype Small is T range 3 downto 0; constant v:U:=2; end;";
    s.set_source(A, user);
    s.set_source(B, defs);
    let files = [(A, "work"), (B, "work")];
    let bad = s.bind(&files).unwrap();
    assert_eq!(
        bad.diagnostics.iter().map(|d| d.code).collect::<Vec<_>>(),
        ["DT0302"]
    );
    s.set_source(B, defs.replace("v:U", "v:T"));
    let fixed = s.bind(&files).unwrap();
    assert!(fixed.diagnostics.is_empty(), "{:?}", fixed.diagnostics);
    assert_eq!(
        fixed
            .definition_at(A, user.find("Small").unwrap())
            .unwrap()
            .range
            .start,
        defs.find("Small").unwrap()
    );
    assert_eq!(bad.text(B), Some(defs));
}
#[test]
fn resolve_call_or_index() {
    let mut s = Session::default();
    let code = "package p is type T is range -1 to 5; type Vec is array (3 downto 0) of T; function f return Vec; function f(x:integer) return integer; constant a:T:=f(1); constant b:integer:=f(1); end;";
    s.set_source(A, code);
    let b = s.bind(&[(A, "work")]).unwrap();
    assert!(b.diagnostics.is_empty(), "{:?}", b.diagnostics);
    for (at, target) in [
        (code.find("f(1)").unwrap(), "f return"),
        (code.rfind("f(1)").unwrap(), "f(x"),
    ] {
        assert_eq!(
            b.definition_at(A, at).unwrap().range.start,
            code.find(target).unwrap()
        );
    }
}

fn check(code: &str) -> downto::binding::Bindings {
    let mut s = Session::default();
    s.set_source(A, format!("package p is {code} end;"));
    s.bind(&[(A, "work")]).unwrap()
}
fn codes(b: &downto::binding::Bindings) -> Vec<&'static str> {
    b.diagnostics.iter().map(|d| d.code).collect()
}
#[test]
fn bounds_and_null_subtypes() {
    let b = check(
        "type T is range -5 to 5; subtype S is T range 3 downto -3; subtype N is S range 8 to 7; constant a:S:=-3; constant b:N:=0; subtype Bad is S range 1 to 4; constant c:Bad:=5;",
    );
    assert_eq!(codes(&b), ["DT0304", "DT0303"]);
    assert_eq!(
        b.expressions[0].expected.bounds.unwrap().direction,
        downto::Direction::Downto
    );
    assert!(b.expressions[1].expected.bounds.unwrap().is_null());
    assert_eq!(
        b.expressions[0].expected.base,
        b.expressions[1].expected.base
    );
}
#[test]
fn ambiguity_and_rejections_are_distinct() {
    use downto::binding::{Rejection, Resolution};
    let b = check(
        "type T is range 0 to 4; type U is range 0 to 4; function f(x:T) return integer; function f(x:U) return integer; constant v:T:=0; constant x:integer:=f(v); constant y:integer:=f(1); constant z:U:=f(v);",
    );
    assert_eq!(codes(&b), ["DT0305", "DT0302"]);
    assert_eq!(b.expressions[1].resolution, Some(Resolution::Call));
    assert_eq!(
        b.expressions[1].candidates[1].rejection,
        Some(Rejection::Argument)
    );
    assert_eq!(
        b.expressions[3].candidates[0].rejection,
        Some(Rejection::Result)
    );
    let at = b.expressions[2].span.range.start;
    assert!(b.definition_at(A, at).is_none());
}
#[test]
fn unsupported_mark_is_a_binding_error() {
    let b = check(
        "constant b:boolean:=1; constant v:integer:=0; constant x:v:=1; constant y:integer:=missing;",
    );
    assert_eq!(codes(&b), ["DT0300", "DT0301", "DT0206"]);
}
#[test]
fn array_index_uses_element_and_checks_range() {
    let b = check(
        "type T is range 0 to 9; type V is array (1 to 2) of T; function values return V; constant data:V:=values; constant x:T:=data(2); constant y:T:=data(0);",
    );
    assert_eq!(codes(&b), ["DT0304"]);
    assert_eq!(
        b.expressions[1].resolution,
        Some(downto::binding::Resolution::Index)
    );
}
#[test]
fn same_base_is_not_a_new_overload() {
    let b = check(
        "subtype S is integer range 0 to 7; function f(x:S) return integer; function f(y:integer) return S;",
    );
    assert_eq!(codes(&b), ["DT0208"]);
}
#[test]
fn cyclic_type_dependencies_terminate() {
    let mut s = Session::default();
    s.set_source(A, "use work.q.all; package p is subtype x is y; end;");
    s.set_source(B, "use work.p.all; package q is subtype y is x; end;");
    let b = s.bind(&[(B, "work"), (A, "work")]).unwrap();
    assert_eq!(codes(&b), ["DT0306"]);
    assert_eq!(b, s.bind(&[(A, "work"), (B, "work")]).unwrap());
}

#[test]
fn imported_overload_set_tracks_edits() {
    use downto::binding::Resolution;
    let mut s = Session::default();
    let defs = include_str!("fixtures/decisions.vhd");
    let user =
        "library lib; use lib.choices.f; use lib.choices.all; entity e is constant x:T:=f(1); end;";
    s.set_source(A, user);
    s.set_source(B, defs);
    let inputs = [(A, "rtl"), (B, "lib")];
    let b = s.bind(&inputs).unwrap();
    assert!(b.diagnostics.is_empty());
    assert_eq!(b.expressions[0].resolution, Some(Resolution::Index));
    assert_eq!(b.expressions[0].candidates.len(), 2);
    let call = user.find("f(1)").unwrap();
    assert_eq!(b.definition_at(A, call).unwrap().source, B);
    s.set_source(B, defs.replace("return integer", "return T"));
    let edited = s.bind(&inputs).unwrap();
    assert_eq!(edited.diagnostics[0].code, "DT0305");
    assert_eq!(edited.diagnostics[0].span.source, A);
    assert!(edited.definition_at(A, call).is_none());
    assert!(b.definition_at(A, call).is_some());
    s.set_source(B, defs);
    assert_eq!(s.bind(&inputs).unwrap(), b);
}
