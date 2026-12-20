package p is constant c : t := a nand b nand c; end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BinaryExpr@31..46
-- CHECK-NEXT: BinaryExpr@31..39
-- CHECK: Nand@40..44 nand
-- CHECK-NEXT: SimpleName@45..46
-- CHECK: input.vhd:40..44: error[DT0106]: nand and nor are not associative; parenthesize
-- CHECK-NOT: error[
