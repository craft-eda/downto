package p is constant c : t := (a); end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK: ParenExpr@31..34
-- CHECK-NEXT: LeftParen@31..32 (
-- CHECK-NEXT: SimpleName@32..33
-- CHECK-NEXT: Identifier@32..33 a
-- CHECK-NEXT: RightParen@33..34 )
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
