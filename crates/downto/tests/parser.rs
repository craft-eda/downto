use downto::{Kind, Parsed, Source, SourceId, parse};

fn checked(text: &str) -> Parsed<'_> {
    let result = parse(Source {
        id: SourceId(7),
        text,
    });
    assert_eq!(
        result
            .tokens
            .iter()
            .map(|t| &text[t.span.range.clone()])
            .collect::<String>(),
        text
    );
    assert!(result.tokens.iter().all(|t| t.span.source == SourceId(7)));
    result
}

#[test]
fn simple_entities() {
    let r = checked(
        "-- ☃\r\nEnTiTy A is end; entity b is -- 😀\n end B; entity C is end entity; entity d is end entity D;",
    );
    assert!(r.diagnostics.is_empty());
    assert_eq!(
        r.entities.iter().map(|e| e.name).collect::<Vec<_>>(),
        ["A", "b", "C", "d"]
    );
    assert_eq!(r.lookup("a").count(), 1);
    assert_eq!(r.lookup("z").count(), 0);
}

#[test]
fn broken_then_valid() {
    for prefix in [
        "entity bad ",
        "entity bad is end ",
        "entity bad is end entity bad ",
        "entity bad is end other;",
        "entity bad is ☃ end entity;",
        "entity bad is port ; end entity;",
        "entity ",
    ] {
        let text = format!("{prefix}-- trivia\r\nentity Ok is end entity ok;");
        let r = checked(&text);
        assert!(!r.diagnostics.is_empty(), "{text}");
        assert_eq!(r.entities.len(), 1, "{text}");
        assert_eq!(r.entities[0].name, "Ok");
        assert_eq!(
            &text[r.entities[0].span.range.clone()],
            "entity Ok is end entity ok;"
        );
    }
}

#[test]
fn missing_semicolon_at_eof() {
    let text = "entity a is end -- trailing\n";
    let r = checked(text);
    assert_eq!(r.missing[0].kind, Kind::Semicolon);
    assert_eq!(r.missing[0].span.range, text.len()..text.len());
    assert!(r.entities.is_empty());
}

#[test]
fn fresh_edit_reindexes() {
    let before = checked("entity e is end; ENTITY E is end;");
    let after = checked("entity f is end; ENTITY E is end;");
    assert_eq!(before.lookup("e").count(), 2);
    assert_eq!(after.lookup("e").count(), 1);
    assert_eq!(after.lookup("F").count(), 1);
}

#[test]
fn delimited_comments_are_trivia() {
    let r = checked("/* entity ghost is end; */ entity good is end;");
    assert_eq!(r.entities.len(), 1);
    assert_eq!(r.entities[0].name, "good");
    assert!(r.diagnostics.is_empty());
    assert_eq!(r.tokens[0].kind, Kind::Comment);
    let r = checked("entity /*\r\n☃ */ a is end; /* entity ghost is end;");
    assert_eq!(r.entities.len(), 1);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].code, "DT0002");
    assert_eq!(
        &r.text[r.diagnostics[0].span.range.clone()],
        "/* entity ghost is end;"
    );
}

#[test]
fn opaque_delimiters_hide_headers() {
    for prefix in [
        r#""entity ghost is end;""#,
        r#""a"" entity ghost is end; ""b""#,
        r"\entity ghost is end;\",
        r"\a\\ entity ghost is end; \\b\",
        r#""entity ghost is end;"#,
        r"\entity ghost is end;",
    ] {
        let text = format!("{prefix}\r\nentity good is end;");
        let r = checked(&text);
        assert_eq!(r.entities.len(), 1, "{text}");
        assert_eq!(r.entities[0].name, "good");
        assert_eq!(r.tokens[0].kind, Kind::Unsupported);
        assert_eq!(r.tokens[0].span.range, 0..prefix.len());
        assert_eq!(r.diagnostics.len(), 1);
    }
}

#[test]
fn malformed_basic_names() {
    for name in ["a_", "a__b"] {
        let text = format!("entity {name} is end; entity valid_2 is end;");
        let r = checked(&text);
        assert_eq!(r.entities.len(), 1);
        assert_eq!(r.entities[0].name, "valid_2");
        assert!(r.diagnostics.iter().any(|d| d.code == "DT0003"));
    }
}
