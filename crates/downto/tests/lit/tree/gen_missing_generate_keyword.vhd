architecture a of e is
begin
  g: for i in v'range
    y(i) <= '0';
  end generate;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ForGenerate@31..83
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: For@34..37 for
-- CHECK-NEXT: ParameterSpecification@38..50
-- CHECK-NEXT: DefiningName@38..39
-- CHECK-NEXT: Identifier@38..39 i
-- CHECK-NEXT: In@40..42 in
-- CHECK-NEXT: AttributeName@43..50
-- CHECK-NEXT: SimpleName@43..44
-- CHECK-NEXT: Identifier@43..44 v
-- CHECK-NEXT: Tick@44..45 '
-- CHECK-NEXT: Range@45..50 range
-- CHECK-NEXT: Generate@50..50 missing
-- CHECK-NEXT: GenerateStatementBody@55..67
-- CHECK-NEXT: ConcurrentStatements@55..67
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@55..67
-- CHECK-NEXT: Application@55..59
-- CHECK-NEXT: SimpleName@55..56
-- CHECK-NEXT: Identifier@55..56 y
-- CHECK-NEXT: AssociationList@56..59
-- CHECK-NEXT: LeftParen@56..57 (
-- CHECK-NEXT: AssociationElement@57..58
-- CHECK-NEXT: SimpleName@57..58
-- CHECK-NEXT: Identifier@57..58 i
-- CHECK-NEXT: RightParen@58..59 )
-- CHECK-NEXT: LessEqual@60..62 <=
-- CHECK-NEXT: Waveform@63..66
-- CHECK-NEXT: WaveformElement@63..66
-- CHECK-NEXT: Literal@63..66
-- CHECK-NEXT: CharacterLiteral@63..66 '0'
-- CHECK-NEXT: Semicolon@66..67 ;
-- CHECK-NEXT: End@70..73 end
-- CHECK-NEXT: Generate@74..82 generate
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:50..50: error[DT0101]: expected 'generate'
-- CHECK-NOT: error[
