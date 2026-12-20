entity e is end;
architecture a of e is
  signal x, y, z : bit;
begin
  g1: case s generate
    when 0 =>
      g2: case t generate
        when 1 =>
          x <= y;
        end;
      end;
    when others =>
      x <= z;
  end generate g1;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: CaseGenerate@72..243
-- CHECK-NEXT: Label@72..75
-- CHECK-NEXT: DefiningName@72..74
-- CHECK-NEXT: Identifier@72..74 g1
-- CHECK-NEXT: Colon@74..75 :
-- CHECK-NEXT: Case@76..80 case
-- CHECK-NEXT: SimpleName@81..82
-- CHECK-NEXT: Identifier@81..82 s
-- CHECK-NEXT: Generate@83..91 generate
-- CHECK-NEXT: CaseGenerateAlternative@96..191
-- CHECK-NEXT: When@96..100 when
-- CHECK-NEXT: Choices@101..102
-- CHECK-NEXT: Literal@101..102
-- CHECK-NEXT: DecimalLiteral@101..102 0
-- CHECK-NEXT: Arrow@103..105 =>
-- CHECK-NEXT: GenerateStatementBody@112..191
-- CHECK-NEXT: ConcurrentStatements@112..191
-- CHECK-NEXT: CaseGenerate@112..191
-- CHECK-NEXT: Label@112..115
-- CHECK-NEXT: DefiningName@112..114
-- CHECK-NEXT: Identifier@112..114 g2
-- CHECK-NEXT: Colon@114..115 :
-- CHECK-NEXT: Case@116..120 case
-- CHECK-NEXT: SimpleName@121..122
-- CHECK-NEXT: Identifier@121..122 t
-- CHECK-NEXT: Generate@123..131 generate
-- CHECK-NEXT: CaseGenerateAlternative@140..180
-- CHECK-NEXT: When@140..144 when
-- CHECK-NEXT: Choices@145..146
-- CHECK-NEXT: Literal@145..146
-- CHECK-NEXT: DecimalLiteral@145..146 1
-- CHECK-NEXT: Arrow@147..149 =>
-- CHECK-NEXT: GenerateStatementBody@160..180
-- CHECK-NEXT: ConcurrentStatements@160..167
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@160..167
-- CHECK-NEXT: SimpleName@160..161
-- CHECK-NEXT: Identifier@160..161 x
-- CHECK-NEXT: LessEqual@162..164 <=
-- CHECK-NEXT: Waveform@165..166
-- CHECK-NEXT: WaveformElement@165..166
-- CHECK-NEXT: SimpleName@165..166
-- CHECK-NEXT: Identifier@165..166 y
-- CHECK-NEXT: Semicolon@166..167 ;
-- CHECK-NEXT: End@176..179 end
-- CHECK-NEXT: Semicolon@179..180 ;
-- CHECK-NEXT: End@187..190 end
-- CHECK-NEXT: Generate@190..190 missing
-- CHECK-NEXT: Semicolon@190..191 ;
-- CHECK-NEXT: CaseGenerateAlternative@196..224
-- CHECK-NEXT: When@196..200 when
-- CHECK-NEXT: Choices@201..207
-- CHECK-NEXT: Others@201..207 others
-- CHECK-NEXT: Arrow@208..210 =>
-- CHECK-NEXT: GenerateStatementBody@217..224
-- CHECK-NEXT: ConcurrentStatements@217..224
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@217..224
-- CHECK-NEXT: SimpleName@217..218
-- CHECK-NEXT: Identifier@217..218 x
-- CHECK-NEXT: LessEqual@219..221 <=
-- CHECK-NEXT: Waveform@222..223
-- CHECK-NEXT: WaveformElement@222..223
-- CHECK-NEXT: SimpleName@222..223
-- CHECK-NEXT: Identifier@222..223 z
-- CHECK-NEXT: Semicolon@223..224 ;
-- CHECK-NEXT: End@227..230 end
-- CHECK-NEXT: Generate@231..239 generate
-- CHECK-NEXT: ClosingName@240..242
-- CHECK-NEXT: Identifier@240..242 g1
-- CHECK-NEXT: Semicolon@242..243 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:190..190: error[DT0101]: expected the closing reserved word
-- CHECK-NOT: error[
