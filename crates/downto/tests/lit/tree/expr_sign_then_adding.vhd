package p is constant c : t := -a + b; end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK: BinaryExpr@31..37
-- CHECK-NEXT: PrefixExpr@31..33
-- CHECK: Plus@34..35 +
-- CHECK-NEXT: SimpleName@36..37
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
