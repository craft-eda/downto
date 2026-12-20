package p is constant c : t := 2 ** 3 ** 4; end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BinaryExpr@31..42
-- CHECK-NEXT: BinaryExpr@31..37
-- CHECK: Power@38..40 **
-- CHECK-NEXT: Literal@41..42
-- CHECK: input.vhd:38..40: error[DT0106]: exponentiation is not associative; parenthesize
-- CHECK-NOT: error[
