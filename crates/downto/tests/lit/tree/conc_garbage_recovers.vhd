architecture a of e is
begin
  ) 3 ;
  y <= a;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..46
-- CHECK-NEXT: Error@31..36
-- CHECK-NEXT: RightParen@31..32 )
-- CHECK-NEXT: DecimalLiteral@33..34 3
-- CHECK-NEXT: Semicolon@35..36 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@39..46
-- CHECK-NEXT: SimpleName@39..40
-- CHECK-NEXT: Identifier@39..40 y
-- CHECK-NEXT: LessEqual@41..43 <=
-- CHECK-NEXT: Waveform@44..45
-- CHECK-NEXT: WaveformElement@44..45
-- CHECK-NEXT: SimpleName@44..45
-- CHECK-NEXT: Identifier@44..45 a
-- CHECK-NEXT: Semicolon@45..46 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..32: error[DT0101]: expected a concurrent statement
-- CHECK-NOT: error[
