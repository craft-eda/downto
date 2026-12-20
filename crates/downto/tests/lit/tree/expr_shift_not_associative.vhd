package p is constant c : t := a sll 1 srl 2; end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BinaryExpr@31..44
-- CHECK-NEXT: BinaryExpr@31..38
-- CHECK: Srl@39..42 srl
-- CHECK-NEXT: Literal@43..44
-- CHECK: input.vhd:39..42: error[DT0106]: shift operators are not associative; parenthesize
-- CHECK-NOT: error[
