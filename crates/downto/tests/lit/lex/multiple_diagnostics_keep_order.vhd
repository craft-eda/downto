entity $ is end; # ;
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:7..8: error[DT0018]
-- CHECK-NEXT: input.vhd:17..18: error[DT0018]
