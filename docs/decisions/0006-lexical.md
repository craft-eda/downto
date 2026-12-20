# 0006 • Complete VHDL-2008 lexer

Context: the lexer recognized only the keywords of the supported grammar and kept strings and extended identifiers as opaque unsupported tokens. A full parser needs every reserved word, literal form and delimiter from IEEE 1076-2008 clause 15.

Alternatives: reserve words incrementally as the grammar grows, or mark malformed tokens with a separate error kind. Incremental reservation silently changes which names are legal with each parser change. An error kind hides the intended category and makes the parser report a second error at the same place.

Decision: reserve all 115 VHDL-2008 words now. Use one flat Kind enum with reserved words first in alphabetical order and add Kind::keyword, Kind::is_keyword and Kind::is_trivia. Kind::Unsupported becomes Kind::Invalid for characters that begin no token. Kind::Decimal becomes Kind::DecimalLiteral, joined by BasedLiteral, CharacterLiteral, StringLiteral, BitStringLiteral, ExtendedIdentifier, ToolDirective and the remaining delimiters. A malformed token keeps its kind. Its diagnostic marks it for the parser, which then reports no further error at that token. Decide the apostrophe from the previous significant token. `downto lex` also prints the spelling of each non-trivia token so that fixtures can match text instead of offsets.

Consequences: reserved words such as `units`, `signal` or `label` can no longer name units or declarations. Code using the removed variants must be renamed. CLI consumers that compare complete lex lines must accept the trailing spelling. Literal values remain for the parser and evaluator. No previous decision is superseded.
