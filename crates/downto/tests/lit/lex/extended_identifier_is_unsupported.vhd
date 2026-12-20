entity \ext id\ is end;
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: 0..6 Entity
-- CHECK-NEXT: 6..7 Whitespace
-- CHECK-NEXT: 7..15 Unsupported
-- CHECK-NEXT: 15..16 Whitespace
-- CHECK-NEXT: 16..18 Is
-- CHECK: input.vhd:7..15: error[DT0001]
