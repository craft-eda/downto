entity e is end; $ entity f is end;
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: 0..6 Entity
-- CHECK: 17..18 Unsupported
-- CHECK-NEXT: 18..19 Whitespace
-- CHECK-NEXT: 19..25 Entity
-- CHECK: input.vhd:17..18: error[DT0001]: unsupported character
