use downto::{Kind, Source, SourceId, lex};
fn run(text: &str) -> downto::Lexed {
    let source = Source {
        id: SourceId(42),
        text,
    };
    let result = lex(source);
    let mut end = 0;
    for t in &result.tokens {
        assert_eq!(t.span.source, source.id);
        assert_eq!(t.span.range.start, end);
        assert!(!t.span.range.is_empty());
        end = t.span.range.end;
    }
    assert_eq!(end, text.len());
    assert_eq!(
        result
            .tokens
            .iter()
            .map(|t| &text[t.span.range.clone()])
            .collect::<String>(),
        text
    );
    result
}

#[test]
fn mixed_case() {
    use Kind::*;
    let r = run("EnTiTy e IS\r\nend entity; -- trailing");
    assert!(r.diagnostics.is_empty());
    assert_eq!(
        r.tokens.iter().map(|t| t.kind).collect::<Vec<_>>(),
        [
            Entity, Whitespace, Identifier, Whitespace, Is, Whitespace, End, Whitespace, Entity,
            Semicolon, Whitespace, Comment
        ]
    );
    assert_eq!(r.tokens[5].span.range, 11..13);
}

#[test]
fn recover_at_next_entity() {
    let r = run("entity a is end;\n💡\nENTITY b is end;");
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].span.range, 17..21);
    assert_eq!(r.diagnostics[0].code, "DT0001");
    assert!(
        r.tokens
            .iter()
            .any(|t| t.kind == Kind::Entity && t.span.range.start == 22)
    );
}
