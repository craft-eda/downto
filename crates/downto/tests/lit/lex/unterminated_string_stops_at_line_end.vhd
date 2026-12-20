entity e is end; "unterminated
entity f is end;
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: 17..30 StringLiteral "unterminated
-- CHECK-NEXT: 30..31 Whitespace
-- CHECK-NEXT: 31..37 Entity
-- CHECK: input.vhd:17..30: error[DT0005]: unterminated string literal
