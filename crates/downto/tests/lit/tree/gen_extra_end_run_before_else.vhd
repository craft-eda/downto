entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: if alt: true generate
    s <= x;
  end alt; end x; end; end alt;
  else b: generate
    s <= x;
  end b;
  end generate g;
  s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: IfGenerate@69..195
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: IfGenerateBranch@72..137
-- CHECK-NEXT: If@72..74 if
-- CHECK-NEXT: Label@75..79
-- CHECK-NEXT: DefiningName@75..78
-- CHECK-NEXT: Identifier@75..78 alt
-- CHECK-NEXT: Colon@78..79 :
-- CHECK-NEXT: SimpleName@80..84
-- CHECK-NEXT: Identifier@80..84 true
-- CHECK-NEXT: Generate@85..93 generate
-- CHECK-NEXT: GenerateStatementBody@98..137
-- CHECK-NEXT: ConcurrentStatements@98..105
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@98..105
-- CHECK-NEXT: SimpleName@98..99
-- CHECK-NEXT: Identifier@98..99 s
-- CHECK-NEXT: LessEqual@100..102 <=
-- CHECK-NEXT: Waveform@103..104
-- CHECK-NEXT: WaveformElement@103..104
-- CHECK-NEXT: SimpleName@103..104
-- CHECK-NEXT: Identifier@103..104 x
-- CHECK-NEXT: Semicolon@104..105 ;
-- CHECK-NEXT: End@108..111 end
-- CHECK-NEXT: ClosingName@112..115
-- CHECK-NEXT: Identifier@112..115 alt
-- CHECK-NEXT: Semicolon@115..116 ;
-- CHECK-NEXT: Error@117..137
-- CHECK-NEXT: End@117..120 end
-- CHECK-NEXT: Identifier@121..122 x
-- CHECK-NEXT: Semicolon@122..123 ;
-- CHECK-NEXT: End@124..127 end
-- CHECK-NEXT: Semicolon@127..128 ;
-- CHECK-NEXT: End@129..132 end
-- CHECK-NEXT: Identifier@133..136 alt
-- CHECK-NEXT: Semicolon@136..137 ;
-- CHECK-NEXT: IfGenerateBranch@140..177
-- CHECK-NEXT: Else@140..144 else
-- CHECK-NEXT: Label@145..147
-- CHECK-NEXT: DefiningName@145..146
-- CHECK-NEXT: Identifier@145..146 b
-- CHECK-NEXT: Colon@146..147 :
-- CHECK-NEXT: Generate@148..156 generate
-- CHECK-NEXT: GenerateStatementBody@161..177
-- CHECK-NEXT: ConcurrentStatements@161..168
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@161..168
-- CHECK-NEXT: SimpleName@161..162
-- CHECK-NEXT: Identifier@161..162 s
-- CHECK-NEXT: LessEqual@163..165 <=
-- CHECK-NEXT: Waveform@166..167
-- CHECK-NEXT: WaveformElement@166..167
-- CHECK-NEXT: SimpleName@166..167
-- CHECK-NEXT: Identifier@166..167 x
-- CHECK-NEXT: Semicolon@167..168 ;
-- CHECK-NEXT: End@171..174 end
-- CHECK-NEXT: ClosingName@175..176
-- CHECK-NEXT: Identifier@175..176 b
-- CHECK-NEXT: Semicolon@176..177 ;
-- CHECK-NEXT: End@180..183 end
-- CHECK-NEXT: Generate@184..192 generate
-- CHECK-NEXT: ClosingName@193..194
-- CHECK-NEXT: Identifier@193..194 g
-- CHECK-NEXT: Semicolon@194..195 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@198..205
-- CHECK-NEXT: SimpleName@198..199
-- CHECK-NEXT: Identifier@198..199 s
-- CHECK-NEXT: LessEqual@200..202 <=
-- CHECK-NEXT: Waveform@203..204
-- CHECK-NEXT: WaveformElement@203..204
-- CHECK-NEXT: SimpleName@203..204
-- CHECK-NEXT: Identifier@203..204 x
-- CHECK-NEXT: Semicolon@204..205 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:117..120: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
