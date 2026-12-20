use downto::{Session, SourceId, binding::Bindings};
const A: SourceId = SourceId(1);
const B: SourceId = SourceId(2);
const LIB: &str =
    "package Defs is constant Width : INTEGER := 1_024; constant D:integer:=width; end;";
fn codes(b: &Bindings) -> Vec<&'static str> {
    b.diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn constant_edits_rebind() {
    let mut s = Session::default();
    let user =
        "library util; use util.defs.WIDTH; package UserPkg is constant N:integer:=Width; end;";
    let files = [(A, "rtl"), (B, "util")];
    s.set_source(A, user);
    s.set_source(B, LIB);
    let bound = s.bind(&files).unwrap();
    assert!(bound.diagnostics.is_empty(), "{:?}", bound.diagnostics);
    for (id, text, name) in [(A, user, "WIDTH"), (A, user, "Width"), (B, LIB, "width")] {
        let target = bound.definition_at(id, text.find(name).unwrap()).unwrap();
        assert_eq!(target.source, B);
        assert_eq!(&LIB[target.range.clone()], "Width");
    }
    s.set_source(B, "package defs is end;");
    let missing = s.bind(&files).unwrap();
    assert_eq!(codes(&missing), ["DT0206", "DT0206"]);
    assert_eq!(bound.text(B), Some(LIB));
    s.set_source(B, LIB);
    assert_eq!(s.bind(&files).unwrap(), bound);
}

#[test]
fn local_visibility_and_selective_import() {
    let mut s = Session::default();
    s.set_source(B, LIB);
    let user = "use work.defs.width; entity cpu is constant Width:integer:=width; constant n:integer:=WIDTH; constant x:integer:=D; end; package second is constant y:integer:=width; end;";
    s.set_source(A, user);
    let b = s.bind(&[(A, "rtc"), (B, "rtc")]).unwrap();
    assert_eq!(codes(&b), ["DT0206", "DT0206"]);
    assert_eq!(
        b.definition_at(A, user.find(":=width").unwrap() + 2)
            .unwrap()
            .source,
        B
    );
    assert_eq!(
        b.definition_at(A, user.find("WIDTH").unwrap())
            .unwrap()
            .source,
        A
    );
}

#[test]
fn ambiguity_is_not_order_dependent() {
    let mut s = Session::default();
    s.set_source(B, LIB);
    let a = "package q is constant width: integer:=1; end; use work.defs.all; use work.q.width; entity e is constant x:integer:=width; end;";
    s.set_source(A, a);
    let b = s.bind(&[(A, "rtl"), (B, "rtl")]).unwrap();
    assert_eq!(codes(&b), ["DT0207"]);
    assert!(b.definition_at(A, a.rfind("width").unwrap()).is_none());
    assert_eq!(b, s.bind(&[(B, "rtl"), (A, "rtl")]).unwrap());
    s.set_source(A, a.replace("work.q.width", "work.defs.width"));
    assert!(
        s.bind(&[(A, "rtl"), (B, "rtl")])
            .unwrap()
            .diagnostics
            .is_empty()
    );
}

#[test]
fn duplicate_members_and_forward_reference() {
    let mut s = Session::default();
    let text = "package q is constant x:integer:=n; constant n:integer:=2; constant N:integer:=3; end; use work.q.all; entity e is constant a:integer:=n; end;";
    s.set_source(A, text);
    let b = s.bind(&[(A, "rtl")]).unwrap();
    assert_eq!(codes(&b), ["DT0206", "DT0208", "DT0207"]);
    assert!(b.definition_at(A, text.rfind(":=n").unwrap() + 2).is_none());
}

#[test]
fn bad_constants_recover() {
    for decl in [
        "constant a:integer:=2_;",
        "constant b: :=1;",
        "constant c:integer:=;",
    ] {
        let mut s = Session::default();
        s.set_source(
            A,
            format!("package broken is {decl} end; entity good is end;"),
        );
        let file = s.analyze(A).unwrap();
        assert!(!file.diagnostics().is_empty());
        let names: Vec<_> = file.units().iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, ["broken", "good"]);
        assert!(file.units()[0].declarations.is_empty());
    }
}

#[test]
fn self_import_cannot_expose_later_members() {
    let mut s = Session::default();
    let text = "use work.q.all; package q is constant a:integer:=n; constant n:integer:=1; end;";
    s.set_source(A, text);
    let result = s.bind(&[(A, "design")]).unwrap();
    assert!(
        result
            .definition_at(A, text.find(":=n").unwrap() + 2)
            .is_none()
    );
    assert_eq!(codes(&result), ["DT0209", "DT0206"]);
}
