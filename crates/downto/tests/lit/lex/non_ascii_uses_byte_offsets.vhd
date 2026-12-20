entity é is end;
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: 0..6 Entity
-- CHECK-NEXT: 6..7 Whitespace
-- CHECK-NEXT: 7..9 Unsupported
-- CHECK-NEXT: 9..10 Whitespace
-- CHECK-NEXT: 10..12 Is
-- CHECK: input.vhd:7..9: error[DT0001]
