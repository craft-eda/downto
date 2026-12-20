architecture a of e is
begin
  v := 1;
  y <= a;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..48
-- CHECK-NEXT: Error@31..38
-- CHECK-NEXT: SimpleName@31..32
-- CHECK-NEXT: Identifier@31..32 v
-- CHECK-NEXT: Error@33..37
-- CHECK-NEXT: Assign@33..35 :=
-- CHECK-NEXT: DecimalLiteral@36..37 1
-- CHECK-NEXT: Semicolon@37..38 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@41..48
-- CHECK-NEXT: SimpleName@41..42
-- CHECK-NEXT: Identifier@41..42 y
-- CHECK-NEXT: LessEqual@43..45 <=
-- CHECK-NEXT: Waveform@46..47
-- CHECK-NEXT: WaveformElement@46..47
-- CHECK-NEXT: SimpleName@46..47
-- CHECK-NEXT: Identifier@46..47 a
-- CHECK-NEXT: Semicolon@47..48 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:33..35: error[DT0101]: a variable assignment is not a concurrent statement
-- CHECK-NOT: error[
