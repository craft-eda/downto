architecture a of e is
begin
  process begin
    q <= d when en = '1' else unaffected;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..96
-- CHECK-NEXT: ConditionalSignalAssignment@49..86
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 q
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: ConditionalWaveforms@54..85
-- CHECK-NEXT: ConditionalWaveform@54..69
-- CHECK-NEXT: Waveform@54..55
-- CHECK-NEXT: WaveformElement@54..55
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 d
-- CHECK-NEXT: When@56..60 when
-- CHECK-NEXT: BinaryExpr@61..69
-- CHECK-NEXT: SimpleName@61..63
-- CHECK-NEXT: Identifier@61..63 en
-- CHECK-NEXT: Equal@64..65 =
-- CHECK-NEXT: Literal@66..69
-- CHECK-NEXT: CharacterLiteral@66..69 '1'
-- CHECK-NEXT: Else@70..74 else
-- CHECK-NEXT: ConditionalWaveform@75..85
-- CHECK-NEXT: Waveform@75..85
-- CHECK-NEXT: Unaffected@75..85 unaffected
-- CHECK-NEXT: Semicolon@85..86 ;
-- CHECK-NEXT: WaitStatement@91..96
-- CHECK-NEXT: Wait@91..95 wait
-- CHECK-NEXT: Semicolon@95..96 ;
