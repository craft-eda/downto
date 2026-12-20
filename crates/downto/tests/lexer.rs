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
    for d in &result.diagnostics {
        assert!(
            text.get(d.span.range.clone())
                .is_some_and(|s| !s.is_empty())
        );
        assert!(d.code.starts_with("DT00") && d.code.len() == 6);
    }
    result
}

/// Significant tokens with their text.
fn tokens(text: &str) -> Vec<(Kind, &str)> {
    run(text)
        .tokens
        .iter()
        .filter(|t| !t.kind.is_trivia())
        .map(|t| (t.kind, &text[t.span.range.clone()]))
        .collect()
}

fn kinds(text: &str) -> Vec<Kind> {
    tokens(text).into_iter().map(|(k, _)| k).collect()
}

fn codes(text: &str) -> Vec<&'static str> {
    run(text).diagnostics.iter().map(|d| d.code).collect()
}

/// Asserts a clean scan to exactly one significant token of `kind`.
fn single(text: &str, kind: Kind) {
    let r = run(text);
    assert!(r.diagnostics.is_empty(), "{text}: {:?}", r.diagnostics);
    assert_eq!(tokens(text), [(kind, text)], "{text}");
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

#[test]
fn every_reserved_word_is_a_keyword() {
    let words: Vec<_> = Kind::keywords().collect();
    assert_eq!(words.len(), 115);
    assert!(words.windows(2).all(|w| w[0].0 < w[1].0));
    for (text, kind) in words {
        assert!(kind.is_keyword() && !kind.is_trivia());
        assert_eq!(kind.keyword_text(), Some(text));
        single(text, kind);
        single(&text.to_ascii_uppercase(), kind);
        assert_eq!(Kind::keyword(text), Some(kind));
        // Prefixes, suffixes and extended spellings are not reserved.
        single(&format!("{text}_1"), Kind::Identifier);
        single(&format!("\\{text}\\"), Kind::ExtendedIdentifier);
    }
    for word in ["view", "private", "integer", "std_logic", "ns"] {
        single(word, Kind::Identifier);
    }
    assert_eq!(Kind::keyword("restrict_guarantee_"), None);
    assert!(!Kind::Identifier.is_keyword());
}

#[test]
fn basic_identifiers() {
    for name in ["a", "A1", "a_b_c", "Ünïcödé_ÿ", "café", "x9_8"] {
        single(name, Kind::Identifier);
    }
    for bad in ["a_", "a__b", "_a", "_1"] {
        assert_eq!(codes(bad), ["DT0003"], "{bad}");
        assert_eq!(kinds(bad), [Kind::Identifier], "{bad}");
    }
    // Multiplication and division signs are not letters.
    assert_eq!(
        kinds("a×b"),
        [Kind::Identifier, Kind::Invalid, Kind::Identifier]
    );
    assert_eq!(codes("a÷b"), ["DT0018"]);
}

#[test]
fn extended_identifiers() {
    for name in [
        r"\bus\",
        r"\a\\b\",
        r"\\\\",
        r"\ 1 + 2 \",
        r"\entity\",
        r"\naïve\",
    ] {
        single(name, Kind::ExtendedIdentifier);
    }
    assert_eq!(codes(r"\\"), ["DT0007"]);
    assert_eq!(
        tokens("\\open\nx"),
        [
            (Kind::ExtendedIdentifier, "\\open"),
            (Kind::Identifier, "x")
        ]
    );
    assert_eq!(codes("\\open\nx"), ["DT0006"]);
    assert_eq!(codes("\\a\tb\\"), ["DT0008"]);
    assert_eq!(codes("\\☃\\"), ["DT0008"]);
    // Adjacent identifiers need a separator.
    assert_eq!(codes(r"\a\b"), ["DT0012"]);
    assert_eq!(codes(r"b\a\"), ["DT0012"]);
}

#[test]
fn decimal_literals() {
    for lit in [
        "0",
        "1_000_000",
        "3.14_15",
        "1E6",
        "1e+6",
        "1.0E-6",
        "2.5e10",
        "007",
        "1_2.3_4e5_6",
    ] {
        single(lit, Kind::DecimalLiteral);
    }
    for (bad, code) in [
        ("1_", "DT0004"),
        ("1__0", "DT0004"),
        ("1.0_", "DT0004"),
        ("1E1_", "DT0004"),
        ("1E-3", "DT0016"),
    ] {
        assert_eq!(codes(bad), [code], "{bad}");
        assert_eq!(kinds(bad), [Kind::DecimalLiteral], "{bad}");
    }
    use Kind::*;
    // A fraction needs digits on both sides, so ranges stay intact.
    assert_eq!(kinds("1..2"), [DecimalLiteral, Dot, Dot, DecimalLiteral]);
    assert_eq!(kinds("1."), [DecimalLiteral, Dot]);
    assert_eq!(kinds("1.e3"), [DecimalLiteral, Dot, Identifier]);
    assert_eq!(
        kinds("x(1)"),
        [Identifier, LeftParen, DecimalLiteral, RightParen]
    );
    // An exponent marker without digits is an adjacent identifier.
    assert_eq!(tokens("2e"), [(DecimalLiteral, "2"), (Identifier, "e")]);
    assert_eq!(codes("2e"), ["DT0012"]);
    assert_eq!(
        kinds("1e+x"),
        [DecimalLiteral, Identifier, Plus, Identifier]
    );
    assert_eq!(codes("10ns"), ["DT0012"]);
    assert!(codes("10 ns").is_empty());
}

#[test]
fn based_literals() {
    for lit in [
        "16#FF#",
        "16#ff_ff#",
        "2#1010_1010#",
        "8#777#",
        "2#1.1#e3",
        "16#F.F#E+2",
        "4#33#",
        "1_6#A#",
        "16:FF:",
        "2:1.1:E3",
    ] {
        single(lit, Kind::BasedLiteral);
    }
    for (bad, code) in [
        ("1#0#", "DT0009"),
        ("17#0#", "DT0009"),
        ("99999999999#0#", "DT0009"),
        ("2#102#", "DT0010"),
        ("16#G#", "DT0010"),
        ("8#8.0#", "DT0010"),
        ("16#FF", "DT0011"),
        ("16##", "DT0011"),
        ("16#.F#", "DT0011"),
        ("16#F_#", "DT0004"),
        ("16#F#E-1", "DT0016"),
    ] {
        assert_eq!(codes(bad), [code], "{bad}");
        assert_eq!(kinds(bad)[0], Kind::BasedLiteral, "{bad}");
    }
    let digits = run("2#123#").diagnostics;
    assert_eq!(
        digits
            .iter()
            .map(|d| d.span.range.clone())
            .collect::<Vec<_>>(),
        [3..4, 4..5]
    );
    assert_eq!(codes("16#F#3"), ["DT0012"]);
    use Kind::*;
    // A colon is only a replacement when it closes the literal.
    assert_eq!(
        kinds("a(1:3)"),
        [
            Identifier,
            LeftParen,
            DecimalLiteral,
            Colon,
            DecimalLiteral,
            RightParen
        ]
    );
    assert_eq!(
        kinds("x : integer := 16#F#;"),
        [
            Identifier,
            Colon,
            Identifier,
            Assign,
            BasedLiteral,
            Semicolon
        ]
    );
}

#[test]
fn character_literals_and_ticks() {
    use Kind::*;
    let cases: &[(&str, &[Kind])] = &[
        ("'a'", &[CharacterLiteral]),
        ("'''", &[CharacterLiteral]),
        ("' '", &[CharacterLiteral]),
        ("x'range", &[Identifier, Tick, Range]),
        ("x'length", &[Identifier, Tick, Identifier]),
        ("x 'high", &[Identifier, Tick, Identifier]),
        (
            "character'('a')",
            &[Identifier, Tick, LeftParen, CharacterLiteral, RightParen],
        ),
        (
            "t'('1')",
            &[Identifier, Tick, LeftParen, CharacterLiteral, RightParen],
        ),
        ("a'b'", &[Identifier, Tick, Identifier, Tick]),
        (
            "f(x)'left",
            &[
                Identifier, LeftParen, Identifier, RightParen, Tick, Identifier,
            ],
        ),
        ("p.all'length", &[Identifier, Dot, All, Tick, Identifier]),
        (
            "v(1)'('0')",
            &[
                Identifier,
                LeftParen,
                DecimalLiteral,
                RightParen,
                Tick,
                LeftParen,
                CharacterLiteral,
                RightParen,
            ],
        ),
        ("\\e\\'event", &[ExtendedIdentifier, Tick, Identifier]),
        (
            "s <= '1';",
            &[Identifier, LessEqual, CharacterLiteral, Semicolon],
        ),
        (
            "('0', '1')",
            &[
                LeftParen,
                CharacterLiteral,
                Comma,
                CharacterLiteral,
                RightParen,
            ],
        ),
        ("when 'x' =>", &[When, CharacterLiteral, Arrow]),
        ("a & '-'", &[Identifier, Ampersand, CharacterLiteral]),
        ("x'\n'a'", &[Identifier, Tick, CharacterLiteral]),
        ("'ab'", &[Tick, Identifier, Tick]),
        ("'", &[Tick]),
        ("'\n'", &[Tick, Tick]),
        (
            "x'subtype'('0')",
            &[
                Identifier,
                Tick,
                Subtype,
                Tick,
                LeftParen,
                CharacterLiteral,
                RightParen,
            ],
        ),
        (
            "subtype lc is character range 'a' to 'z';",
            &[
                Subtype,
                Identifier,
                Is,
                Identifier,
                Range,
                CharacterLiteral,
                To,
                CharacterLiteral,
                Semicolon,
            ],
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(kinds(text), *expected, "{text}");
    }
    assert!(codes("x'('a')").is_empty());
    assert_eq!(codes("'\t'"), ["DT0008"]);
    assert_eq!(codes("'☃'"), ["DT0008"]);
    assert_eq!(tokens("'é'"), [(CharacterLiteral, "'é'")]);
}

#[test]
fn string_literals() {
    for lit in [
        r#""""#,
        r#""a""b""#,
        r#""""""#,
        "\"Ünïcödé ÿ\"",
        "%a%%b%",
        r#""--x""#,
    ] {
        single(lit, Kind::StringLiteral);
    }
    let text = "report \"open\nentity e";
    assert_eq!(
        tokens(text),
        [
            (Kind::Report, "report"),
            (Kind::StringLiteral, "\"open"),
            (Kind::Entity, "entity"),
            (Kind::Identifier, "e")
        ]
    );
    assert_eq!(codes(text), ["DT0005"]);
    assert_eq!(run(text).diagnostics[0].span.range, 7..12);
    assert_eq!(codes("\"a\r\n\""), ["DT0005", "DT0005"]);
    assert_eq!(codes("\"a\tb\""), ["DT0008"]);
    assert_eq!(codes("\"€\""), ["DT0008"]);
    // `%` replaces quotation marks only when the literal contains none.
    assert_eq!(codes("%a\"b%"), ["DT0019"]);
    assert_eq!(run("%a\"b%").diagnostics[0].span.range, 2..3);
    assert_eq!(codes("X%\"0%"), ["DT0019"]);
    assert_eq!(kinds("X%\"0%"), [Kind::BitStringLiteral]);
    assert_eq!(codes("\"a\"\"\""), [] as [&str; 0]);
}

#[test]
fn bit_string_literals() {
    for lit in [
        r#"B"1010""#,
        r#"b"1_0""#,
        r#"O"17""#,
        r#"X"DEAD_beef""#,
        r#"x"""#,
        r#"UB"01""#,
        r#"UO"7""#,
        r#"UX"F""#,
        r#"SB"10""#,
        r#"SO"7""#,
        r#"SX"F""#,
        r#"D"255""#,
        r#"12X"F-""#,
        r#"7UO"7""#,
        r#"8SX"F""#,
        r#"16d"65535""#,
        r#"X"ZZ_-1""#,
        r#"B"UX01ZWLH-""#,
        r#"X%FF%"#,
        r#"1_2B"0""#,
    ] {
        single(lit, Kind::BitStringLiteral);
    }
    for (bad, code) in [
        (r#"B"102""#, "DT0013"),
        (r#"O"8""#, "DT0013"),
        (r#"D"F""#, "DT0013"),
        (r#"D"-""#, "DT0013"),
        (r#"X"_F""#, "DT0004"),
        (r#"X"F__F""#, "DT0004"),
        (r#"X"F_""#, "DT0004"),
        (r#"12Q"0""#, "DT0017"),
        (r#"8UD"1""#, "DT0017"),
        ("X\"F\n", "DT0014"),
        ("X\"\t\"", "DT0008"),
    ] {
        assert_eq!(codes(bad), [code], "{bad}");
        assert_eq!(kinds(bad)[0], Kind::BitStringLiteral, "{bad}");
    }
    use Kind::*;
    // Without a length, only base specifiers start a bit string.
    assert_eq!(kinds(r#"Q"0""#), [Identifier, StringLiteral]);
    assert_eq!(kinds(r#"UD"1""#), [Identifier, StringLiteral]);
    assert_eq!(kinds(r#"x "1""#), [Identifier, StringLiteral]);
    assert_eq!(kinds(r#"X"A""B""#), [BitStringLiteral, StringLiteral]);
}

#[test]
fn delimiters() {
    use Kind::*;
    let all = [
        ("&", Ampersand),
        ("'", Tick),
        ("(", LeftParen),
        (")", RightParen),
        ("*", Star),
        ("+", Plus),
        (",", Comma),
        ("-", Minus),
        (".", Dot),
        ("/", Slash),
        (":", Colon),
        (";", Semicolon),
        ("<", Less),
        ("=", Equal),
        (">", Greater),
        ("|", Bar),
        ("!", Bar),
        ("[", LeftBracket),
        ("]", RightBracket),
        ("?", Question),
        ("@", At),
        ("^", Caret),
        ("{", LeftBrace),
        ("}", RightBrace),
        ("=>", Arrow),
        ("**", Power),
        (":=", Assign),
        ("/=", NotEqual),
        (">=", GreaterEqual),
        ("<=", LessEqual),
        ("<>", Box),
        ("??", Condition),
        ("?=", MatchEqual),
        ("?/=", MatchNotEqual),
        ("?<", MatchLess),
        ("?<=", MatchLessEqual),
        ("?>", MatchGreater),
        ("?>=", MatchGreaterEqual),
        ("<<", DoubleLess),
        (">>", DoubleGreater),
    ];
    for (text, kind) in all {
        single(text, kind);
    }
    // Longest match, then the remainder.
    assert_eq!(kinds("<=>"), [LessEqual, Greater]);
    assert_eq!(kinds("?/"), [Question, Slash]);
    assert_eq!(kinds("***"), [Power, Star]);
    assert_eq!(kinds(":=="), [Assign, Equal]);
    assert_eq!(kinds("?<=="), [MatchLessEqual, Equal]);
    assert_eq!(kinds("<<<"), [DoubleLess, Less]);
    assert_eq!(
        kinds("a|->b"),
        [Identifier, Bar, Minus, Greater, Identifier]
    );
    assert_eq!(
        kinds("<<signal .tb.dut.q : bit>>"),
        [
            DoubleLess,
            Signal,
            Dot,
            Identifier,
            Dot,
            Identifier,
            Dot,
            Identifier,
            Colon,
            Identifier,
            DoubleGreater
        ]
    );
    assert_eq!(kinds("^.^.x"), [Caret, Dot, Caret, Dot, Identifier]);
    for bad in ["#", "$", "~", "_", "#1"] {
        assert_eq!(codes(bad), ["DT0018"], "{bad}");
        assert_eq!(kinds(bad)[0], Invalid, "{bad}");
    }
}

#[test]
fn comments_and_directives() {
    use Kind::*;
    let text = "a -- \"x' \\ ☃\nb /* multi\nline ☃ */ c\n`if FOO = \"1\" then\n  `warning \"x\"\nd";
    let r = run(text);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(
        kinds(text),
        [Identifier, Identifier, Identifier, Identifier]
    );
    let trivia: Vec<_> = r
        .tokens
        .iter()
        .filter(|t| matches!(t.kind, Comment | ToolDirective))
        .map(|t| (t.kind, &text[t.span.range.clone()]))
        .collect();
    assert_eq!(
        trivia,
        [
            (Comment, "-- \"x' \\ ☃"),
            (Comment, "/* multi\nline ☃ */"),
            (ToolDirective, "`if FOO = \"1\" then"),
            (ToolDirective, "`warning \"x\""),
        ]
    );
    assert_eq!(codes("` x"), ["DT0015"]);
    assert_eq!(codes("/* /* */ */"), [] as [&str; 0]);
    assert_eq!(kinds("/* /* */ */"), [Star, Slash]);
    assert_eq!(codes("a /* open"), ["DT0002"]);
    assert_eq!(kinds("a --\n-b"), [Identifier, Minus, Identifier]);
    // Vertical tab and form feed end a line, so they end a line comment.
    for effector in ['\u{B}', '\u{C}'] {
        let text = format!("-- c{effector}entity e");
        assert_eq!(kinds(&text), [Entity, Identifier]);
        assert_eq!(run(&text).tokens[0].span.range, 0..4);
        // A literal cut by the effector keeps the rest of its physical line.
        for (text, kind, code) in [
            (format!("\"a{effector}b\" x"), StringLiteral, "DT0005"),
            (format!("\\a{effector}b\\ x"), ExtendedIdentifier, "DT0006"),
            (format!("X\"1{effector}0\" x"), BitStringLiteral, "DT0014"),
        ] {
            let r = run(&text);
            assert_eq!(codes(&text), [code], "{text:?}");
            assert_eq!(r.tokens.len(), 1, "{text:?}");
            assert_eq!(r.tokens[0].kind, kind);
        }
        assert_eq!(
            kinds(&format!("\"a{effector}\nb")),
            [StringLiteral, Identifier]
        );
    }
    // A tick after a comment still sees the preceding name.
    assert_eq!(kinds("x /* c */ 'y"), [Identifier, Tick, Identifier]);
}

#[test]
fn character_set() {
    use Kind::*;
    // NBSP, VT and FF separate tokens.
    let text = "a\u{A0}b\u{B}c\u{C}d\te";
    assert!(run(text).diagnostics.is_empty());
    assert_eq!(kinds(text), [Identifier; 5]);
    assert_eq!(run("a\u{A0}b").tokens[1].kind, Whitespace);
    for c in [
        '\0', '\u{7}', '\u{7F}', '\u{85}', '\u{9F}', '\u{100}', '☃', '😀',
    ] {
        let text = format!("a{c}b");
        let r = run(&text);
        assert_eq!(codes(&text), ["DT0001"], "{c:?}");
        assert_eq!(r.diagnostics[0].span.range, 1..1 + c.len_utf8());
        assert_eq!(kinds(&text), [Identifier, Invalid, Identifier]);
    }
    // Each invalid scalar is a separate token.
    assert_eq!(kinds("☃☃"), [Invalid, Invalid]);
    for c in ['¢', '§', '«', '¿', '°'] {
        assert_eq!(codes(&c.to_string()), ["DT0018"], "{c}");
    }
}

#[test]
fn realistic_unit() {
    use Kind::*;
    let text = r#"library ieee; use ieee.numeric_std.all;
entity \fifo/top\ is
  generic (DEPTH : positive := 2#1_0000#; INIT : std_logic_vector := 8UX"A5");
  port (clk, rst : in std_ulogic; q : out unsigned(7 downto 0));
end entity;
architecture rtl of \fifo/top\ is
  signal s : bit_vector(q'range);
begin
  s <= (others => '0') when ?? rst else to_bitvector(q) ?= x"5a";
  q <= unsigned'(x"FF") when rst = '1' else <<signal .top.c : unsigned>>;
end architecture rtl;"#;
    let r = run(text);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let t = tokens(text);
    assert!(t.contains(&(BasedLiteral, "2#1_0000#")));
    assert!(t.contains(&(BitStringLiteral, r#"8UX"A5""#)));
    assert!(t.contains(&(ExtendedIdentifier, r"\fifo/top\")));
    assert!(t.contains(&(Condition, "??")));
    assert!(t.contains(&(MatchEqual, "?=")));
    assert!(t.contains(&(CharacterLiteral, "'0'")));
    assert!(
        t.windows(3)
            .any(|w| w == [(Identifier, "q"), (Tick, "'"), (Range, "range")])
    );
    assert!(
        t.windows(3)
            .any(|w| w == [(Identifier, "unsigned"), (Tick, "'"), (LeftParen, "(")])
    );
    assert_eq!(t.iter().filter(|(k, _)| *k == DoubleGreater).count(), 1);
}

// Deterministic pseudo-random inputs built from fragments that stress every
// lexical rule. Lexing never panics and always reproduces the input.
#[test]
fn lossless_on_nasty_inputs() {
    const PIECES: &[&str] = &[
        "\"", "'", "\\", "%", "#", ":", "`", "/*", "*/", "--", "\n", "\r", "\r\n", " ", "\t",
        "\u{A0}", "\u{B}", "\0", "☃", "😀", "é", "×", "_", "__", "1", "16", "#F", "e", "E-", "+",
        ".", "x", "UX", "SB", "D", "?", "?/", "<", ">", "=", "/", "*", "!", "|", "a", "entity",
        "\"\"", "''", "(", ")", "$", "~", "{", "^", "\u{7F}", "\u{9F}",
    ];
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..4000 {
        let len = next() % 24;
        let text: String = (0..len)
            .map(|_| PIECES[(next() % PIECES.len() as u64) as usize])
            .collect();
        let r = run(&text);
        for t in &r.tokens {
            if t.kind == Kind::Invalid {
                assert!(
                    r.diagnostics.iter().any(|d| d.span.range == t.span.range),
                    "{text:?}"
                );
            }
        }
        assert!(
            r.diagnostics
                .windows(2)
                .all(|w| w[0].span.range.start <= w[1].span.range.start)
        );
    }
    // Every prefix of a realistic file also round-trips.
    let text = include_str!("fixtures/units.vhd");
    for end in (0..=text.len()).filter(|&i| text.is_char_boundary(i)) {
        run(&text[..end]);
    }
}
