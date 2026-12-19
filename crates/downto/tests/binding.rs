use downto::{Session, SourceId, binding::InputError};
const A: SourceId = SourceId(1);
const B: SourceId = SourceId(2);
const C: SourceId = SourceId(3);

#[test]
fn imports_follow_edits_and_keep_old_text() {
    let mut s = Session::default();
    let user = "library Util; use UTIL.words.all; entity cpu is end;";
    s.set_source(A, user);
    s.set_source(B, "");
    let sources = [(A, "rtl"), (B, "util")];
    let old = s.bind(&sources).unwrap();
    assert_eq!(old.diagnostics[0].code, "DT0202");
    let package = "package Words is end package;";
    s.set_source(B, package);
    let linked = s.bind(&sources).unwrap();
    assert!(linked.diagnostics.is_empty(), "{:?}", linked.diagnostics);
    assert_eq!(linked, s.bind(&[(B, "UTIL"), (A, "RTL")]).unwrap());
    let target = linked
        .definition_at(A, user.find("words").unwrap())
        .unwrap();
    assert_eq!(target.source, B);
    s.set_source(B, "package other is end;");
    assert_eq!(s.bind(&sources).unwrap().diagnostics[0].code, "DT0202");
    assert_eq!(&linked.text(B).unwrap()[target.range.clone()], "Words");
    assert_eq!(old.text(B), Some(""));
}
#[test]
fn secondary_units_are_library_relative() {
    let mut s = Session::default();
    let rtl =
        "architecture RTL of Cpu is begin end architecture; package body Math is end package body;";
    s.set_source(A, rtl);
    s.set_source(B, "entity cpu is end; package math is end;");
    s.set_source(C, "entity cpu is end; package math is end;");
    let linked = s
        .bind(&[(C, "elsewhere"), (A, "core"), (B, "Core")])
        .unwrap();
    assert!(linked.diagnostics.is_empty(), "{:?}", linked.diagnostics);
    for token in ["Cpu", "Math"] {
        let pos = rtl.find(token).unwrap();
        assert_eq!(linked.definition_at(A, pos).unwrap().source, B);
        assert!(linked.definition_at(A, pos + token.len()).is_none());
    }
    let missing = s.bind(&[(A, "core"), (C, "elsewhere")]).unwrap();
    assert_eq!(missing.diagnostics.len(), 2);
}
#[test]
fn ambiguous_primary_has_no_arbitrary_winner() {
    let mut s = Session::default();
    s.set_source(A, "entity a is end;");
    s.set_source(B, "entity A is end;");
    s.set_source(C, "architecture x of a is begin end;");
    let linked = s.bind(&[(A, "work"), (C, "work"), (B, "work")]).unwrap();
    assert!(linked.diagnostics.iter().any(|e| e.code == "DT0201"));
    assert!(linked.diagnostics.iter().any(|e| e.code == "DT0203"));
    assert!(linked.definition_at(C, 18).is_none());
}
#[test]
fn imports_are_local_and_ordered() {
    let mut s = Session::default();
    s.set_source(A,"library L; use l.p.all; entity a is end; use l.p.all; library l; entity b is end; use work.p.all; entity c is end;");
    s.set_source(B, "package p is end;");
    let linked = s.bind(&[(A, "rtl"), (B, "L")]).unwrap();
    let codes = linked
        .diagnostics
        .iter()
        .map(|e| e.code)
        .collect::<Vec<_>>();
    assert_eq!(codes, ["DT0200", "DT0202"]);
}
#[test]
fn invalid_host_mappings_are_rejected() {
    let mut s = Session::default();
    s.set_source(A, "");
    assert_eq!(
        s.bind(&[(B, "lib")]).unwrap_err(),
        InputError::UnknownSource(B)
    );
    assert_eq!(
        s.bind(&[(A, "lib"), (A, "other")]).unwrap_err(),
        InputError::DuplicateSource(A)
    );
}

#[test]
fn architecture_names_are_scoped_by_entity() {
    let mut s = Session::default();
    s.set_source(A,"entity a is end; entity b is end; architecture rtl of work.a is begin end; architecture rtl of b is begin end;");
    s.set_source(B, "architecture RTL of A is begin end;");
    let linked = s.bind(&[(A, "lib")]).unwrap();
    assert!(linked.diagnostics.is_empty());
    let both = s.bind(&[(A, "lib"), (B, "LIB")]).unwrap();
    assert_eq!(
        both.diagnostics.iter().map(|d| d.code).collect::<Vec<_>>(),
        ["DT0201", "DT0201"]
    );
}

#[test]
fn wrong_kind_and_library_do_not_bind() {
    let mut s = Session::default();
    s.set_source(A,"entity cpu is end; package body cpu is end; library Other; architecture rtl of Other.cpu is begin end;");
    s.set_source(B, "entity cpu is end;");
    let result = s.bind(&[(A, "rtl"), (B, "other")]).unwrap();
    assert_eq!(
        result
            .diagnostics
            .iter()
            .map(|d| d.code)
            .collect::<Vec<_>>(),
        ["DT0204", "DT0205"]
    );
}

#[test]
fn invalid_targets_do_not_shadow_local_architectures() {
    let mut s = Session::default();
    s.set_source(A,"library x; architecture rtl of x.cpu is begin end; entity cpu is end; architecture rtl of cpu is begin end; architecture rtl of absent.cpu is begin end;");
    let report = s.bind(&[(A, "y")]).unwrap();
    assert_eq!(
        report
            .diagnostics
            .iter()
            .map(|d| d.code)
            .collect::<Vec<_>>(),
        ["DT0205", "DT0200"]
    );
}
