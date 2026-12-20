architecture a of e is
begin
  g: if USE_REG generate
    q <= d when rising_edge(clk);
  end generate g;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..105
-- CHECK-NEXT: IfGenerate@31..105
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: IfGenerateBranch@34..87
-- CHECK-NEXT: If@34..36 if
-- CHECK-NEXT: SimpleName@37..44
-- CHECK-NEXT: Identifier@37..44 USE_REG
-- CHECK-NEXT: Generate@45..53 generate
-- CHECK-NEXT: GenerateStatementBody@58..87
-- CHECK-NEXT: ConcurrentStatements@58..87
-- CHECK-NEXT: ConcurrentConditionalSignalAssignment@58..87
-- CHECK-NEXT: SimpleName@58..59
-- CHECK-NEXT: Identifier@58..59 q
-- CHECK-NEXT: LessEqual@60..62 <=
-- CHECK-NEXT: ConditionalWaveforms@63..86
-- CHECK-NEXT: ConditionalWaveform@63..86
-- CHECK-NEXT: Waveform@63..64
-- CHECK-NEXT: WaveformElement@63..64
-- CHECK-NEXT: SimpleName@63..64
-- CHECK-NEXT: Identifier@63..64 d
-- CHECK-NEXT: When@65..69 when
-- CHECK-NEXT: Application@70..86
-- CHECK-NEXT: SimpleName@70..81
-- CHECK-NEXT: Identifier@70..81 rising_edge
-- CHECK-NEXT: AssociationList@81..86
-- CHECK-NEXT: LeftParen@81..82 (
-- CHECK-NEXT: AssociationElement@82..85
-- CHECK-NEXT: SimpleName@82..85
-- CHECK-NEXT: Identifier@82..85 clk
-- CHECK-NEXT: RightParen@85..86 )
-- CHECK-NEXT: Semicolon@86..87 ;
-- CHECK-NEXT: End@90..93 end
-- CHECK-NEXT: Generate@94..102 generate
-- CHECK-NEXT: ClosingName@103..104
-- CHECK-NEXT: Identifier@103..104 g
-- CHECK-NEXT: Semicolon@104..105 ;
