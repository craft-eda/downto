package p is constant c : t := a = b = c; end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BinaryExpr@31..40
-- CHECK-NEXT: BinaryExpr@31..36
-- CHECK: Equal@37..38 =
-- CHECK-NEXT: SimpleName@39..40
-- CHECK: input.vhd:37..38: error[DT0106]: relational operators are not associative; parenthesize
-- CHECK-NOT: error[
