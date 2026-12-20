package p is
  type r is record a : bit; end record q;
  constant k : integer := 1;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: RecordTypeDefinition@25..53
-- CHECK-NEXT: Record@25..31 record
-- CHECK-NEXT: ElementDeclaration@32..40
-- CHECK: End@41..44 end
-- CHECK-NEXT: Record@45..51 record
-- CHECK-NEXT: ClosingName@52..53
-- CHECK: ConstantDeclaration@57..83
-- CHECK: input.vhd:52..53: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: error[
