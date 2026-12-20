architecture a of e is
begin
  reg: process (clk, rst) is
  begin
    q <= d;
  end process reg;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..96
-- CHECK-NEXT: ProcessStatement@31..96
-- CHECK-NEXT: Label@31..35
-- CHECK-NEXT: DefiningName@31..34
-- CHECK-NEXT: Identifier@31..34 reg
-- CHECK-NEXT: Colon@34..35 :
-- CHECK-NEXT: Process@36..43 process
-- CHECK-NEXT: LeftParen@44..45 (
-- CHECK-NEXT: SensitivityList@45..53
-- CHECK-NEXT: SimpleName@45..48
-- CHECK-NEXT: Identifier@45..48 clk
-- CHECK-NEXT: Comma@48..49 ,
-- CHECK-NEXT: SimpleName@50..53
-- CHECK-NEXT: Identifier@50..53 rst
-- CHECK-NEXT: RightParen@53..54 )
-- CHECK-NEXT: Is@55..57 is
-- CHECK-NEXT: DeclarativePart@60..60
-- CHECK-NEXT: Begin@60..65 begin
-- CHECK-NEXT: SequentialStatements@70..77
-- CHECK-NEXT: SimpleSignalAssignment@70..77
-- CHECK-NEXT: SimpleName@70..71
-- CHECK-NEXT: Identifier@70..71 q
-- CHECK-NEXT: LessEqual@72..74 <=
-- CHECK-NEXT: Waveform@75..76
-- CHECK-NEXT: WaveformElement@75..76
-- CHECK-NEXT: SimpleName@75..76
-- CHECK-NEXT: Identifier@75..76 d
-- CHECK-NEXT: Semicolon@76..77 ;
-- CHECK-NEXT: End@80..83 end
-- CHECK-NEXT: Process@84..91 process
-- CHECK-NEXT: ClosingName@92..95
-- CHECK-NEXT: Identifier@92..95 reg
-- CHECK-NEXT: Semicolon@95..96 ;
