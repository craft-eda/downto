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
    // Unterminated or unnamed units are not indexed.
    for prefix in [
        "entity bad ",
        "entity bad is end ",
        "entity bad is end entity bad ",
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
    // Errors inside a terminated unit, including its closing name, keep it.
    for prefix in [
        "entity bad is end other;",
        "entity bad is ☃ end entity;",
        "entity bad is port ; end entity;",
    ] {
        let text = format!("{prefix}-- trivia\r\nentity Ok is end entity ok;");
        let r = checked(&text);
        assert_eq!(r.diagnostics.len(), 1, "{text}: {:?}", r.diagnostics);
        assert_eq!(
            r.entities.iter().map(|e| e.name).collect::<Vec<_>>(),
            ["bad", "Ok"],
            "{text}"
        );
        assert_eq!(&text[r.entities[0].span.range.clone()], prefix);
    }
}

#[test]
fn missing_semicolon_at_eof() {
    let text = "entity a is end -- trailing\n";
    let r = checked(text);
    assert_eq!(r.missing[0].kind, Kind::Semicolon);
    // The marker sits right after `end`, before the trailing comment.
    let end = text.find(" --").unwrap();
    assert_eq!(r.missing[0].span.range, end..end);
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
        let quoted = if prefix.starts_with('"') {
            Kind::StringLiteral
        } else {
            Kind::ExtendedIdentifier
        };
        assert_eq!(r.tokens[0].kind, quoted);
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

#[test]
fn unit_context_spans() {
    use downto::UnitKind::*;
    let text = include_str!("fixtures/units.vhd");
    let r = checked(text);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(
        r.units.iter().map(|u| u.kind).collect::<Vec<_>>(),
        [Package, PackageBody, Entity, Architecture]
    );
    assert_eq!(r.entities.len(), 1);
    for u in &r.units {
        assert_eq!(&text[u.name_span.range.clone()], u.name);
        if u.kind != Entity {
            assert!(u.libraries.is_empty() && u.uses.is_empty());
        }
    }
    let chip = &r.units[2];
    assert_eq!(chip.libraries[1].text, "Aux");
    let clause = &chip.uses[0];
    assert_eq!(&text[clause.span.range.clone()], "use Lib.Types.all;");
    assert_eq!(&text[clause.library.span.range.clone()], "Lib");
    assert_eq!(&text[clause.package.span.range.clone()], "Types");
    let target = r.units[3].entity.as_ref().unwrap();
    assert_eq!(target.text, "CHIP");
    assert_eq!(&text[target.span.range.clone()], "CHIP");
    let mut session = downto::Session::default();
    session.set_source(SourceId(7), text);
    assert_eq!(session.analyze(SourceId(7)).unwrap().units(), r.units);
}

#[test]
fn recover_context_and_units() {
    for (prefix, kept) in [
        ("library first; architecture rtl of x is end;", 1),
        ("package body p is end package;", 1),
        ("package a is end", 0),
        ("library first; use first.p.;", 0),
        ("library first; package bad is end other;", 1),
        ("use first.p.all; entity e is end architecture;", 1),
    ] {
        let text = format!("{prefix} library good; use good.pkg.all; package ok is end;");
        let r = checked(&text);
        assert!(!r.diagnostics.is_empty(), "{text}");
        assert_eq!(r.units.len(), kept + 1, "{text}");
        let ok = r.units.last().unwrap();
        assert_eq!(ok.name, "ok");
        // Context items before the unit stay with it, even after an error.
        assert_eq!(ok.libraries.last().unwrap().text, "good", "{text}");
        assert_eq!(ok.uses.last().unwrap().package.text, "pkg", "{text}");
    }
    assert!(!checked("library foo;").diagnostics.is_empty());
    for header in [
        "package p is end;",
        "package body p is end;",
        "architecture a of x is begin end;",
    ] {
        let r = checked(&format!("package b is end {header}")).units;
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].span.range.start, 17);
    }
}

#[test]
fn selected_architecture_target() {
    let r = checked("architecture rtl of Work.Chip is begin end;");
    assert!(r.diagnostics.is_empty());
    assert_eq!(r.units[0].entity_library.as_ref().unwrap().text, "Work");
    assert_eq!(r.units[0].entity.as_ref().unwrap().text, "Chip");
}

#[test]
fn reserved_words_are_not_unit_names() {
    for word in [
        "signal",
        "Units",
        "LABEL",
        "context",
        "vunit",
        "parameter",
        "sequence",
    ] {
        let text = format!("entity {word} is end; package {word} is end; entity ok is end;");
        let r = checked(&text);
        assert_eq!(r.units.len(), 1, "{text}");
        assert_eq!(r.units[0].name, "ok");
        assert!(r.diagnostics.iter().all(|d| d.code == "DT0101"), "{text}");
        assert!(!r.diagnostics.is_empty());
    }
    // Words reserved only after VHDL-2008 remain names.
    let r = checked("entity view is end; package private is end;");
    assert!(r.diagnostics.is_empty());
    assert_eq!(r.units.len(), 2);
}

#[test]
fn malformed_literals_do_not_cascade() {
    for (text, code, units) in [
        (
            r#"package p is constant c : t := 16#FG#; end;"#,
            "DT0010",
            1,
        ),
        (r#"package p is constant c : t := "open"#, "DT0005", 0),
        (r#"package p is constant c : t := 1_; end;"#, "DT0004", 1),
        (r#"package p is constant c : t := 1E-2; end;"#, "DT0016", 1),
    ] {
        let r = checked(text);
        let codes: Vec<_> = r.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, [code], "{text}");
        assert_eq!(r.units.len(), units, "{text}");
    }
}
