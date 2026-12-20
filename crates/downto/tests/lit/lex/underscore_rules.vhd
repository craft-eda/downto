a_b __c d_
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: 0..3 Identifier a_b
-- CHECK-NEXT: 3..4 Whitespace
-- CHECK-NEXT: 4..7 Identifier __c
-- CHECK-NEXT: 7..8 Whitespace
-- CHECK-NEXT: 8..10 Identifier d_
-- CHECK: input.vhd:4..7: error[DT0003]: invalid underscore in basic identifier
-- CHECK-NEXT: input.vhd:8..10: error[DT0003]: invalid underscore in basic identifier
