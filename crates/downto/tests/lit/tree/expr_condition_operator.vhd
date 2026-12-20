package p is constant c : t := ?? a; end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK: PrefixExpr@31..35
-- CHECK-NEXT: Condition@31..33 ??
-- CHECK-NEXT: SimpleName@34..35
-- CHECK-NEXT: Identifier@34..35 a
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
