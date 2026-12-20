entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: if alt: true generate
    s <= x;
  end alt; end; end alt; end;
  elsif b: false generate
    s <= x;
  end b;
  end generate g;
  s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: IfGenerate@69..200
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: IfGenerateBranch@72..135
-- CHECK-NEXT: If@72..74 if
-- CHECK-NEXT: Label@75..79
-- CHECK-NEXT: DefiningName@75..78
-- CHECK-NEXT: Identifier@75..78 alt
-- CHECK-NEXT: Colon@78..79 :
-- CHECK-NEXT: SimpleName@80..84
-- CHECK-NEXT: Identifier@80..84 true
-- CHECK-NEXT: Generate@85..93 generate
-- CHECK-NEXT: GenerateStatementBody@98..135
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
-- CHECK-NEXT: Error@117..135
-- CHECK-NEXT: End@117..120 end
-- CHECK-NEXT: Semicolon@120..121 ;
-- CHECK-NEXT: End@122..125 end
-- CHECK-NEXT: Identifier@126..129 alt
-- CHECK-NEXT: Semicolon@129..130 ;
-- CHECK-NEXT: End@131..134 end
-- CHECK-NEXT: Semicolon@134..135 ;
-- CHECK-NEXT: IfGenerateBranch@138..182
-- CHECK-NEXT: Elsif@138..143 elsif
-- CHECK-NEXT: Label@144..146
-- CHECK-NEXT: DefiningName@144..145
-- CHECK-NEXT: Identifier@144..145 b
-- CHECK-NEXT: Colon@145..146 :
-- CHECK-NEXT: SimpleName@147..152
-- CHECK-NEXT: Identifier@147..152 false
-- CHECK-NEXT: Generate@153..161 generate
-- CHECK-NEXT: GenerateStatementBody@166..182
-- CHECK-NEXT: ConcurrentStatements@166..173
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@166..173
-- CHECK-NEXT: SimpleName@166..167
-- CHECK-NEXT: Identifier@166..167 s
-- CHECK-NEXT: LessEqual@168..170 <=
-- CHECK-NEXT: Waveform@171..172
-- CHECK-NEXT: WaveformElement@171..172
-- CHECK-NEXT: SimpleName@171..172
-- CHECK-NEXT: Identifier@171..172 x
-- CHECK-NEXT: Semicolon@172..173 ;
-- CHECK-NEXT: End@176..179 end
-- CHECK-NEXT: ClosingName@180..181
-- CHECK-NEXT: Identifier@180..181 b
-- CHECK-NEXT: Semicolon@181..182 ;
-- CHECK-NEXT: End@185..188 end
-- CHECK-NEXT: Generate@189..197 generate
-- CHECK-NEXT: ClosingName@198..199
-- CHECK-NEXT: Identifier@198..199 g
-- CHECK-NEXT: Semicolon@199..200 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@203..210
-- CHECK-NEXT: SimpleName@203..204
-- CHECK-NEXT: Identifier@203..204 s
-- CHECK-NEXT: LessEqual@205..207 <=
-- CHECK-NEXT: Waveform@208..209
-- CHECK-NEXT: WaveformElement@208..209
-- CHECK-NEXT: SimpleName@208..209
-- CHECK-NEXT: Identifier@208..209 x
-- CHECK-NEXT: Semicolon@209..210 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:117..120: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
