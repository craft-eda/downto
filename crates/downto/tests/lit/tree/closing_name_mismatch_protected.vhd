package p is
  type q is protected end protected z;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ProtectedTypeDefinition@25..50
-- CHECK-NEXT: Protected@25..34 protected
-- CHECK-NEXT: DeclarativePart@35..35
-- CHECK-NEXT: End@35..38 end
-- CHECK-NEXT: Protected@39..48 protected
-- CHECK-NEXT: ClosingName@49..50
-- CHECK: input.vhd:49..50: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: error[
