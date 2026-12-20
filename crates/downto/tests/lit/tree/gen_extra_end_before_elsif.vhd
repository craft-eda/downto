entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: if alt: true generate
    s <= x;
  end alt; end;
  elsif b: false generate
    s <= x;
  end b;
  end generate g;
  s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: IfGenerate@69..186
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: IfGenerateBranch@72..121
-- CHECK-NEXT: If@72..74 if
-- CHECK-NEXT: Label@75..79
-- CHECK-NEXT: DefiningName@75..78
-- CHECK-NEXT: Identifier@75..78 alt
-- CHECK-NEXT: Colon@78..79 :
-- CHECK-NEXT: SimpleName@80..84
-- CHECK-NEXT: Identifier@80..84 true
-- CHECK-NEXT: Generate@85..93 generate
-- CHECK-NEXT: GenerateStatementBody@98..121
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
-- CHECK-NEXT: Error@117..121
-- CHECK-NEXT: End@117..120 end
-- CHECK-NEXT: Semicolon@120..121 ;
-- CHECK-NEXT: IfGenerateBranch@124..168
-- CHECK-NEXT: Elsif@124..129 elsif
-- CHECK-NEXT: Label@130..132
-- CHECK-NEXT: DefiningName@130..131
-- CHECK-NEXT: Identifier@130..131 b
-- CHECK-NEXT: Colon@131..132 :
-- CHECK-NEXT: SimpleName@133..138
-- CHECK-NEXT: Identifier@133..138 false
-- CHECK-NEXT: Generate@139..147 generate
-- CHECK-NEXT: GenerateStatementBody@152..168
-- CHECK-NEXT: ConcurrentStatements@152..159
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@152..159
-- CHECK-NEXT: SimpleName@152..153
-- CHECK-NEXT: Identifier@152..153 s
-- CHECK-NEXT: LessEqual@154..156 <=
-- CHECK-NEXT: Waveform@157..158
-- CHECK-NEXT: WaveformElement@157..158
-- CHECK-NEXT: SimpleName@157..158
-- CHECK-NEXT: Identifier@157..158 x
-- CHECK-NEXT: Semicolon@158..159 ;
-- CHECK-NEXT: End@162..165 end
-- CHECK-NEXT: ClosingName@166..167
-- CHECK-NEXT: Identifier@166..167 b
-- CHECK-NEXT: Semicolon@167..168 ;
-- CHECK-NEXT: End@171..174 end
-- CHECK-NEXT: Generate@175..183 generate
-- CHECK-NEXT: ClosingName@184..185
-- CHECK-NEXT: Identifier@184..185 g
-- CHECK-NEXT: Semicolon@185..186 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@189..196
-- CHECK-NEXT: SimpleName@189..190
-- CHECK-NEXT: Identifier@189..190 s
-- CHECK-NEXT: LessEqual@191..193 <=
-- CHECK-NEXT: Waveform@194..195
-- CHECK-NEXT: WaveformElement@194..195
-- CHECK-NEXT: SimpleName@194..195
-- CHECK-NEXT: Identifier@194..195 x
-- CHECK-NEXT: Semicolon@195..196 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:117..120: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
