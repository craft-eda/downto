//! Lossless VHDL-2008 lexer (IEEE 1076-2008 clause 15).
//!
//! The input is UTF-8. Each Unicode scalar from U+0000 to U+00FF denotes the
//! ISO 8859-1 character with the same code, which is the VHDL character set.
//! Any other scalar is accepted only inside comments and tool directives.
use crate::{Diagnostic, Lexed, Source, Span, Token};

macro_rules! kinds {
    (
        keywords { $($keyword:ident = $text:literal,)* }
        other { $($(#[$meta:meta])* $other:ident,)* }
    ) => {
        /// Token kinds. Reserved words come first, in alphabetical order.
        #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Kind {
            $($keyword,)*
            $($(#[$meta])* $other,)*
        }
        /// Sorted by spelling for binary search.
        const KEYWORDS: &[(&str, Kind)] = &[$(($text, Kind::$keyword),)*];
    };
}

kinds! {
    keywords {
        Abs = "abs", Access = "access", After = "after", Alias = "alias", All = "all",
        And = "and", Architecture = "architecture", Array = "array", Assert = "assert",
        Assume = "assume", AssumeGuarantee = "assume_guarantee", Attribute = "attribute",
        Begin = "begin", Block = "block", Body = "body", Buffer = "buffer", Bus = "bus",
        Case = "case", Component = "component", Configuration = "configuration",
        Constant = "constant", Context = "context", Cover = "cover", Default = "default",
        Disconnect = "disconnect", Downto = "downto", Else = "else", Elsif = "elsif",
        End = "end", Entity = "entity", Exit = "exit", Fairness = "fairness", File = "file",
        For = "for", Force = "force", Function = "function", Generate = "generate",
        Generic = "generic", Group = "group", Guarded = "guarded", If = "if",
        Impure = "impure", In = "in", Inertial = "inertial", Inout = "inout", Is = "is",
        Label = "label", Library = "library", Linkage = "linkage", Literal = "literal",
        Loop = "loop", Map = "map", Mod = "mod", Nand = "nand", New = "new", Next = "next",
        Nor = "nor", Not = "not", Null = "null", Of = "of", On = "on", Open = "open",
        Or = "or", Others = "others", Out = "out", Package = "package",
        Parameter = "parameter", Port = "port", Postponed = "postponed",
        Procedure = "procedure", Process = "process", Property = "property",
        Protected = "protected", Pure = "pure", Range = "range", Record = "record",
        Register = "register", Reject = "reject", Release = "release", Rem = "rem",
        Report = "report", Restrict = "restrict", RestrictGuarantee = "restrict_guarantee",
        Return = "return", Rol = "rol", Ror = "ror", Select = "select",
        Sequence = "sequence", Severity = "severity", Shared = "shared", Signal = "signal",
        Sla = "sla", Sll = "sll", Sra = "sra", Srl = "srl", Strong = "strong",
        Subtype = "subtype", Then = "then", To = "to", Transport = "transport",
        Type = "type", Unaffected = "unaffected", Units = "units", Until = "until",
        Use = "use", Variable = "variable", Vmode = "vmode", Vprop = "vprop",
        Vunit = "vunit", Wait = "wait", When = "when", While = "while", With = "with",
        Xnor = "xnor", Xor = "xor",
    }
    other {
        /// Separators: space, no-break space and format effectors.
        Whitespace,
        /// `--` to end of line, or a delimited `/* */` comment.
        Comment,
        /// A grave accent and the rest of its line.
        ToolDirective,
        /// Basic identifier that is not a reserved word.
        Identifier,
        /// `\...\` with doubled backslashes. Never a reserved word.
        ExtendedIdentifier,
        /// Decimal abstract literal with optional fraction and exponent.
        DecimalLiteral,
        /// `base#digits[.digits]#[exponent]`, also with `:` replacing both `#`.
        BasedLiteral,
        /// A graphic character between apostrophes.
        CharacterLiteral,
        /// Quoted with `"` or the replacement `%`, with the delimiter doubled.
        StringLiteral,
        /// `[length] base_specifier "bit_value"`.
        BitStringLiteral,
        Ampersand,
        /// Apostrophe that introduces an attribute or qualified expression.
        Tick,
        LeftParen,
        RightParen,
        Star,
        Plus,
        Comma,
        Minus,
        Dot,
        Slash,
        Colon,
        Semicolon,
        Less,
        Equal,
        Greater,
        /// `|` or its replacement `!`.
        Bar,
        LeftBracket,
        RightBracket,
        Question,
        At,
        /// `^` in relative external pathnames.
        Caret,
        /// `{`, kept for PSL.
        LeftBrace,
        /// `}`, kept for PSL.
        RightBrace,
        Arrow,
        Power,
        Assign,
        NotEqual,
        GreaterEqual,
        LessEqual,
        Box,
        /// `??`
        Condition,
        MatchEqual,
        MatchNotEqual,
        MatchLess,
        MatchLessEqual,
        MatchGreater,
        MatchGreaterEqual,
        DoubleLess,
        DoubleGreater,
        /// A character that cannot begin any token.
        Invalid,
    }
}

impl Kind {
    /// Reserved word with this spelling, ignoring ASCII case.
    pub fn keyword(word: &str) -> Option<Kind> {
        let mut buf = [0u8; 18];
        let lower = buf.get_mut(..word.len())?;
        lower.copy_from_slice(word.as_bytes());
        lower.make_ascii_lowercase();
        KEYWORDS
            .binary_search_by(|(k, _)| k.as_bytes().cmp(lower))
            .ok()
            .map(|i| KEYWORDS[i].1)
    }

    /// Lower-case spelling of a reserved word.
    pub fn keyword_text(self) -> Option<&'static str> {
        KEYWORDS.get(self as usize).map(|&(text, _)| text)
    }

    pub fn is_keyword(self) -> bool {
        (self as usize) < KEYWORDS.len()
    }

    /// Whitespace, comments and tool directives.
    pub fn is_trivia(self) -> bool {
        matches!(self, Kind::Whitespace | Kind::Comment | Kind::ToolDirective)
    }

    /// All reserved words in alphabetical order.
    pub fn keywords() -> impl Iterator<Item = (&'static str, Kind)> {
        KEYWORDS.iter().copied()
    }

    // Lexically identifiers or abstract literals need a separator between them.
    fn needs_separator(self) -> bool {
        self.is_keyword()
            || matches!(
                self,
                Kind::Identifier
                    | Kind::ExtendedIdentifier
                    | Kind::DecimalLiteral
                    | Kind::BasedLiteral
            )
    }
}

/// Graphic characters of ISO 8859-1.
pub(crate) fn is_graphic(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{A0}'..='\u{FF}')
}

fn is_letter(c: char) -> bool {
    c.is_ascii_alphabetic()
        || (matches!(c, '\u{C0}'..='\u{FF}') && !matches!(c, '\u{D7}' | '\u{F7}'))
}

fn is_word(c: char) -> bool {
    is_letter(c) || c.is_ascii_digit() || c == '_'
}

fn is_separator(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{A0}')
}

/// Format effectors other than horizontal tab end a line (LRM 15.3).
fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\u{B}' | '\u{C}' | '\r')
}

struct Lexer<'a> {
    source: Source<'a>,
    pos: usize,
    out: Lexed,
    /// Last token that is not trivia.
    significant: Option<Kind>,
}

impl Lexer<'_> {
    fn peek(&self) -> Option<char> {
        // An ASCII byte is a character of its own, read without decoding.
        match self.source.text.as_bytes().get(self.pos) {
            Some(&b) if b.is_ascii() => Some(char::from(b)),
            Some(_) => self.source.text[self.pos..].chars().next(),
            None => None,
        }
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.source.text[self.pos..].chars().nth(n)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn eat_while(&mut self, f: impl Fn(char) -> bool) {
        while self.peek().is_some_and(&f) {
            self.bump();
        }
    }

    fn error(&mut self, range: std::ops::Range<usize>, code: &'static str, message: &'static str) {
        self.out.diagnostics.push(Diagnostic {
            code,
            message,
            span: Span {
                source: self.source.id,
                range,
            },
        });
    }

    fn token(&mut self) {
        let start = self.pos;
        let Some(c) = self.bump() else { return };
        let kind = match c {
            c if is_separator(c) => {
                self.eat_while(is_separator);
                Kind::Whitespace
            }
            '-' if self.eat('-') => {
                self.eat_while(|c| !is_line_end(c));
                Kind::Comment
            }
            '/' if self.eat('*') => {
                // Delimited comments end at the first closing pair.
                match self.source.text[self.pos..].find("*/") {
                    Some(at) => self.pos += at + 2,
                    None => {
                        self.pos = self.source.text.len();
                        self.error(start..self.pos, "DT0002", "unterminated delimited comment");
                    }
                }
                Kind::Comment
            }
            '`' => {
                if !self.peek().is_some_and(is_letter) {
                    self.error(
                        start..self.pos,
                        "DT0015",
                        "tool directive requires an identifier after '`'",
                    );
                }
                self.eat_while(|c| !is_line_end(c));
                Kind::ToolDirective
            }
            '"' | '%' => self.string(start, c),
            '\\' => self.extended_identifier(start),
            '\'' => self.tick(start),
            '0'..='9' => self.number(start),
            c if is_letter(c) => self.word(start),
            '_' if self.peek().is_some_and(is_word) => {
                self.eat_while(is_word);
                self.error(
                    start..self.pos,
                    "DT0003",
                    "invalid underscore in basic identifier",
                );
                Kind::Identifier
            }
            '&' => Kind::Ampersand,
            '(' => Kind::LeftParen,
            ')' => Kind::RightParen,
            '[' => Kind::LeftBracket,
            ']' => Kind::RightBracket,
            '{' => Kind::LeftBrace,
            '}' => Kind::RightBrace,
            '+' => Kind::Plus,
            ',' => Kind::Comma,
            '-' => Kind::Minus,
            '.' => Kind::Dot,
            ';' => Kind::Semicolon,
            '@' => Kind::At,
            '^' => Kind::Caret,
            '|' | '!' => Kind::Bar,
            '*' if self.eat('*') => Kind::Power,
            '*' => Kind::Star,
            '/' if self.eat('=') => Kind::NotEqual,
            '/' => Kind::Slash,
            ':' if self.eat('=') => Kind::Assign,
            ':' => Kind::Colon,
            '=' if self.eat('>') => Kind::Arrow,
            '=' => Kind::Equal,
            '<' if self.eat('=') => Kind::LessEqual,
            '<' if self.eat('>') => Kind::Box,
            '<' if self.eat('<') => Kind::DoubleLess,
            '<' => Kind::Less,
            '>' if self.eat('=') => Kind::GreaterEqual,
            '>' if self.eat('>') => Kind::DoubleGreater,
            '>' => Kind::Greater,
            '?' if self.eat('?') => Kind::Condition,
            '?' if self.eat('=') => Kind::MatchEqual,
            '?' if self.peek() == Some('/') && self.peek_at(1) == Some('=') => {
                self.pos += 2;
                Kind::MatchNotEqual
            }
            '?' if self.eat('<') => {
                if self.eat('=') {
                    Kind::MatchLessEqual
                } else {
                    Kind::MatchLess
                }
            }
            '?' if self.eat('>') => {
                if self.eat('=') {
                    Kind::MatchGreaterEqual
                } else {
                    Kind::MatchGreater
                }
            }
            '?' => Kind::Question,
            c if is_graphic(c) => {
                self.error(start..self.pos, "DT0018", "character cannot begin a token");
                Kind::Invalid
            }
            _ => {
                self.error(
                    start..self.pos,
                    "DT0001",
                    "character outside the VHDL character set",
                );
                Kind::Invalid
            }
        };
        if kind.needs_separator()
            && let Some(prev) = self.out.tokens.last()
            && prev.kind.needs_separator()
        {
            self.error(
                start..self.pos,
                "DT0012",
                "separator required after identifier or abstract literal",
            );
        }
        if !kind.is_trivia() {
            self.significant = Some(kind);
        }
        self.out.tokens.push(Token {
            kind,
            span: Span {
                source: self.source.id,
                range: start..self.pos,
            },
        });
    }

    /// Report each non-graphic character in `range`.
    fn graphic_only(&mut self, range: std::ops::Range<usize>) {
        let text = self.source.text;
        for (i, c) in text[range.clone()].char_indices() {
            if !is_graphic(c) {
                let at = range.start + i;
                self.error(
                    at..at + c.len_utf8(),
                    "DT0008",
                    "literal contains a character that is not graphic",
                );
            }
        }
    }

    fn string(&mut self, start: usize, quote: char) -> Kind {
        let closed = loop {
            match self.peek() {
                Some(c) if !is_line_end(c) => {
                    self.bump();
                    if c == quote && !self.eat(quote) {
                        break true;
                    }
                }
                _ => break false,
            }
        };
        self.graphic_only(start + 1..self.pos);
        self.percent_without_quotes(quote, start + 1..self.pos);
        if !closed {
            self.rest_of_line();
            self.error(start..self.pos, "DT0005", "unterminated string literal");
        }
        Kind::StringLiteral
    }

    /// A `%` replacement is allowed only if the literal has no `"`.
    fn percent_without_quotes(&mut self, quote: char, range: std::ops::Range<usize>) {
        if quote != '%' {
            return;
        }
        for (i, _) in self.source.text[range.clone()].match_indices('"') {
            let at = range.start + i;
            self.error(
                at..at + 1,
                "DT0019",
                "quotation mark in a literal delimited by '%'",
            );
        }
    }

    // A malformed literal cut by a vertical tab or form feed keeps the rest of
    // its physical line, so the tail does not start a second literal.
    fn rest_of_line(&mut self) {
        self.eat_while(|c| !matches!(c, '\n' | '\r'));
    }

    fn extended_identifier(&mut self, start: usize) -> Kind {
        let mut closed = false;
        while let Some(c) = self.peek().filter(|&c| !is_line_end(c)) {
            self.bump();
            if c == '\\' && !self.eat('\\') {
                closed = true;
                break;
            }
        }
        self.graphic_only(start + 1..self.pos);
        if !closed {
            self.rest_of_line();
            self.error(
                start..self.pos,
                "DT0006",
                "unterminated extended identifier",
            );
        } else if self.pos - start == 2 {
            self.error(start..self.pos, "DT0007", "extended identifier is empty");
        }
        Kind::ExtendedIdentifier
    }

    // An apostrophe after a name, `)`, `]`, `all` or the attribute `subtype`
    // begins an attribute or a qualified expression. Elsewhere `'c'` is a
    // character literal. `range` is excluded: `x'range` never prefixes a
    // tick, while `character range 'a' to 'z'` needs character literals.
    fn tick(&mut self, start: usize) -> Kind {
        let after_name = matches!(
            self.significant,
            Some(
                Kind::Identifier
                    | Kind::ExtendedIdentifier
                    | Kind::RightParen
                    | Kind::RightBracket
                    | Kind::All
                    | Kind::Subtype
            )
        );
        if !after_name
            && let Some(c) = self.peek().filter(|&c| !is_line_end(c))
            && self.peek_at(1) == Some('\'')
        {
            self.pos += c.len_utf8() + 1;
            self.graphic_only(start + 1..self.pos - 1);
            return Kind::CharacterLiteral;
        }
        Kind::Tick
    }

    fn word(&mut self, start: usize) -> Kind {
        self.eat_while(is_word);
        let word = &self.source.text[start..self.pos];
        if matches!(self.peek(), Some('"' | '%')) && base_specifier(word).is_some() {
            return self.bit_string(start, self.pos);
        }
        if word.ends_with('_') || word.as_bytes().windows(2).any(|w| w == b"__") {
            self.error(
                start..self.pos,
                "DT0003",
                "invalid underscore in basic identifier",
            );
        }
        Kind::keyword(word).unwrap_or(Kind::Identifier)
    }

    /// Digits and underscores, reporting misplaced underscores.
    fn digits(&mut self, valid: impl Fn(char) -> bool) -> std::ops::Range<usize> {
        let start = self.pos;
        self.eat_while(|c| valid(c) || c == '_');
        let group = &self.source.text[start..self.pos];
        if group.starts_with('_') || group.ends_with('_') || group.contains("__") {
            self.error(start..self.pos, "DT0004", "invalid underscore in literal");
        }
        start..self.pos
    }

    fn number(&mut self, start: usize) -> Kind {
        self.pos = start;
        let integer = self.digits(|c| c.is_ascii_digit());
        // A length prefix before a base specifier makes a bit string literal.
        let letters = self.source.text[self.pos..]
            .bytes()
            .take_while(u8::is_ascii_alphabetic)
            .count();
        if (1..=2).contains(&letters)
            && matches!(
                self.source.text.as_bytes().get(self.pos + letters),
                Some(b'"' | b'%')
            )
        {
            let spec = self.pos..self.pos + letters;
            self.pos += letters;
            if base_specifier(&self.source.text[spec.clone()]).is_none() {
                self.error(spec, "DT0017", "invalid bit string base specifier");
            }
            return self.bit_string(start, self.pos);
        }
        let replacement = self.peek() == Some(':') && self.closing_colon();
        if self.peek() == Some('#') || replacement {
            return self.based(start, integer);
        }
        if self.peek() == Some('.') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
            self.bump();
            self.digits(|c| c.is_ascii_digit());
        }
        let real = self.source.text[start..self.pos].contains('.');
        self.exponent(real);
        Kind::DecimalLiteral
    }

    // `:` replaces `#` only when a closing `:` follows the based digits.
    fn closing_colon(&self) -> bool {
        let rest = &self.source.text[self.pos + 1..];
        let len = rest
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.'))
            .count();
        len > 0 && rest.as_bytes().get(len) == Some(&b':')
    }

    fn exponent(&mut self, real: bool) {
        let sign = match self.peek_at(1) {
            Some(s @ ('+' | '-')) => Some(s),
            _ => None,
        };
        let digit = self.peek_at(1 + usize::from(sign.is_some()));
        if !matches!(self.peek(), Some('e' | 'E')) || !digit.is_some_and(|c| c.is_ascii_digit()) {
            return;
        }
        let start = self.pos;
        self.pos += 1 + usize::from(sign.is_some());
        self.digits(|c| c.is_ascii_digit());
        if sign == Some('-') && !real {
            self.error(
                start..self.pos,
                "DT0016",
                "integer literal has a negative exponent",
            );
        }
    }

    fn based(&mut self, start: usize, integer: std::ops::Range<usize>) -> Kind {
        let delimiter = self.bump().expect("caller saw a delimiter");
        let base = self.source.text[integer.clone()]
            .bytes()
            .filter(u8::is_ascii_digit)
            .try_fold(0u32, |n, d| {
                n.checked_mul(10)?.checked_add(u32::from(d - b'0'))
            })
            .filter(|b| (2..=16).contains(b));
        if base.is_none() {
            self.error(integer, "DT0009", "base must be between 2 and 16");
        }
        let mut groups = vec![self.digits(|c| c.is_ascii_alphanumeric())];
        let real = self.eat('.');
        if real {
            groups.push(self.digits(|c| c.is_ascii_alphanumeric()));
        }
        if !self.eat(delimiter) {
            self.error(
                start..self.pos,
                "DT0011",
                "based literal requires a closing '#'",
            );
            return Kind::BasedLiteral;
        }
        for group in groups {
            if group.is_empty() {
                self.error(start..self.pos, "DT0011", "based literal requires digits");
            }
            let Some(base) = base else { continue };
            for (i, c) in self.source.text[group.clone()].char_indices() {
                if c != '_' && c.to_digit(36).is_none_or(|d| d >= base) {
                    let at = group.start + i;
                    self.error(at..at + 1, "DT0010", "digit is not valid for the base");
                }
            }
        }
        self.exponent(real);
        Kind::BasedLiteral
    }

    fn bit_string(&mut self, start: usize, spec_end: usize) -> Kind {
        let spec_start = self.source.text[start..spec_end]
            .rfind(|c: char| c.is_ascii_digit() || c == '_')
            .map_or(start, |i| start + i + 1);
        let radix = base_specifier(&self.source.text[spec_start..spec_end]);
        let quote = self.bump().expect("caller saw a quote");
        let value = self.pos;
        self.eat_while(|c| c != quote && !is_line_end(c));
        let value = value..self.pos;
        self.percent_without_quotes(quote, value.clone());
        if !self.eat(quote) {
            self.rest_of_line();
            self.error(start..self.pos, "DT0014", "unterminated bit string literal");
        }
        let text = &self.source.text[value.clone()];
        if text.starts_with('_') || text.ends_with('_') || text.contains("__") {
            self.error(value.clone(), "DT0004", "invalid underscore in literal");
        }
        self.graphic_only(value.clone());
        if let Some(radix) = radix {
            for (i, c) in text.char_indices() {
                let digit = if radix == 10 {
                    c == '_' || c.is_ascii_digit()
                } else {
                    !c.is_ascii_digit() || c.is_digit(radix)
                };
                if !digit {
                    let at = value.start + i;
                    self.error(
                        at..at + c.len_utf8(),
                        "DT0013",
                        "character is not valid for the bit string base",
                    );
                }
            }
        }
        Kind::BitStringLiteral
    }
}

/// Radix of a bit string base specifier.
fn base_specifier(spec: &str) -> Option<u32> {
    let spec = spec.to_ascii_lowercase();
    let base = spec.strip_prefix(['u', 's']).unwrap_or(&spec);
    match (base, spec.len()) {
        ("b", _) => Some(2),
        ("o", _) => Some(8),
        ("x", _) => Some(16),
        ("d", 1) => Some(10),
        _ => None,
    }
}

/// Lex the complete VHDL-2008 token set. Concatenated token spans reproduce
/// the source exactly. Malformed tokens keep their intended kind and carry
/// at least one diagnostic.
pub fn lex(source: Source<'_>) -> Lexed {
    let mut lexer = Lexer {
        source,
        pos: 0,
        out: Lexed::default(),
        significant: None,
    };
    while lexer.pos < source.text.len() {
        lexer.token();
    }
    lexer.out.diagnostics.sort_by_key(|d| d.span.range.start);
    lexer.out
}
