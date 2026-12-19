use downto::{Session, Source, SourceId, parse};
use std::sync::Arc;

#[test]
fn file_granularity_and_old_snapshot() {
    let mut s = Session::default();
    let a = SourceId(1);
    let b = SourceId(2);
    assert!(s.analyze(a).is_none());
    s.set_source(a, "entity a is end;");
    s.set_source(b, "entity b is end;");
    let old = s.analyze(a).unwrap();
    let other = s.analyze(b).unwrap();
    assert!(Arc::ptr_eq(&old, &s.analyze(a).unwrap()));
    s.set_source(a, "entity a is end;");
    assert!(Arc::ptr_eq(&old, &s.analyze(a).unwrap()));
    s.set_source(a, "entity updated is end;");
    let new = s.analyze(a).unwrap();
    assert!(!Arc::ptr_eq(&old, &new));
    assert_eq!(new.lookup("UPDATED").count(), 1);
    assert!(Arc::ptr_eq(&other, &s.analyze(b).unwrap()));
    drop(s);
    assert_eq!(old.text(), "entity a is end;");
    assert_eq!(old.lookup("a").count(), 1);
}

#[test]
fn edits_match_fresh_parse() {
    let mut s = Session::default();
    let id = SourceId(4);
    for text in [
        "entity a is end\n entity b is end;",
        "entity a is end; entity b is end;",
        "-- ☃\r\nentity A is end; entity a is end;",
        "/* entity ghost is end; */ entity b is end wrong;",
        "",
        "entity a is end\n entity b is end;",
    ] {
        s.set_source(id, text);
        let snapshot = s.analyze(id).unwrap();
        let fresh = parse(Source { id, text });
        assert_eq!(snapshot.text(), text);
        assert_eq!(snapshot.tokens(), fresh.tokens);
        assert_eq!(snapshot.missing(), fresh.missing);
        assert_eq!(snapshot.diagnostics(), fresh.diagnostics);
        assert!(
            snapshot
                .entities()
                .iter()
                .map(|e| (e.name.as_str(), &e.span))
                .eq(fresh.entities.iter().map(|e| (e.name, &e.span)))
        );
        for name in ["A", "b", "ghost"] {
            assert!(
                snapshot
                    .lookup(name)
                    .map(|e| &e.span)
                    .eq(fresh.lookup(name).map(|e| &e.span))
            );
        }
    }
}

#[test]
fn independent_sessions() {
    let mut x = Session::default();
    let mut y = Session::default();
    let id = SourceId(0);
    x.set_source(id, "entity a is end;");
    y.set_source(id, "entity b is end;");
    assert_eq!(x.analyze(id).unwrap().lookup("a").count(), 1);
    assert_eq!(y.analyze(id).unwrap().lookup("a").count(), 0);
}
