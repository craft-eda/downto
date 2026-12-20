package p is
  type t is range 0 to 9 units a; end units b;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: PhysicalTypeDefinition@25..58
-- CHECK-NEXT: Range@25..30 range
-- CHECK-NEXT: RangeExpr@31..37
-- CHECK: Units@38..43 units
-- CHECK-NEXT: PrimaryUnitDeclaration@44..46
-- CHECK: End@47..50 end
-- CHECK-NEXT: Units@51..56 units
-- CHECK-NEXT: ClosingName@57..58
-- CHECK: input.vhd:57..58: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: error[
