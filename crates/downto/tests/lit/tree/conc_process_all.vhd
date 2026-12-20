architecture a of e is
begin
  comb: process (all)
  begin
    y <= a and b;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..91
-- CHECK-NEXT: ProcessStatement@31..91
-- CHECK-NEXT: Label@31..36
-- CHECK-NEXT: DefiningName@31..35
-- CHECK-NEXT: Identifier@31..35 comb
-- CHECK-NEXT: Colon@35..36 :
-- CHECK-NEXT: Process@37..44 process
-- CHECK-NEXT: LeftParen@45..46 (
-- CHECK-NEXT: SensitivityList@46..49
-- CHECK-NEXT: All@46..49 all
-- CHECK-NEXT: RightParen@49..50 )
-- CHECK-NEXT: DeclarativePart@53..53
-- CHECK-NEXT: Begin@53..58 begin
-- CHECK-NEXT: SequentialStatements@63..76
-- CHECK-NEXT: SimpleSignalAssignment@63..76
-- CHECK-NEXT: SimpleName@63..64
-- CHECK-NEXT: Identifier@63..64 y
-- CHECK-NEXT: LessEqual@65..67 <=
-- CHECK-NEXT: Waveform@68..75
-- CHECK-NEXT: WaveformElement@68..75
-- CHECK-NEXT: BinaryExpr@68..75
-- CHECK-NEXT: SimpleName@68..69
-- CHECK-NEXT: Identifier@68..69 a
-- CHECK-NEXT: And@70..73 and
-- CHECK-NEXT: SimpleName@74..75
-- CHECK-NEXT: Identifier@74..75 b
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NEXT: End@79..82 end
-- CHECK-NEXT: Process@83..90 process
-- CHECK-NEXT: Semicolon@90..91 ;
