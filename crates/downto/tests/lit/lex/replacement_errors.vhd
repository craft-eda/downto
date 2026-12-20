-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- `%` may replace quotation marks only when the literal contains none, and a
-- literal cut by a form feed keeps the rest of its physical line.
constant a : string := %say "hi"%;
constant b : bit_vector := X%"0%;
constant c : string := "pagebreak";
constant ok : string := %fine%;
-- CHECK: StringLiteral %say "hi"%
-- CHECK-NEXT: Semicolon ;
-- CHECK: BitStringLiteral X%"0%
-- CHECK-NEXT: Semicolon ;
-- CHECK: StringLiteral "page\u{c}break";
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Constant constant
-- CHECK: StringLiteral %fine%
-- CHECK: error[DT0019]: quotation mark in a literal delimited by '%'
-- CHECK-NEXT: error[DT0019]: quotation mark in a literal delimited by '%'
-- CHECK-NEXT: error[DT0019]: quotation mark in a literal delimited by '%'
-- CHECK-NEXT: error[DT0005]: unterminated string literal
-- CHECK-NOT: error
