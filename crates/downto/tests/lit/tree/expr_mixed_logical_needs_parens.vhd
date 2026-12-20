package p is constant c : t := a and b or c; end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BinaryExpr@31..43
-- CHECK-NEXT: BinaryExpr@31..38
-- CHECK: Or@39..41 or
-- CHECK-NEXT: SimpleName@42..43
-- CHECK: input.vhd:39..41: error[DT0106]: parentheses are required to mix logical operators
-- CHECK-NOT: error[
