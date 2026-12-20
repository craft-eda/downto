entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: if alt: true generate
    s <= x;
  end alt; end;
  else b: generate
    s <= x;
  end b;
  end generate g;
  s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: IfGenerate@69..179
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
-- CHECK-NEXT: IfGenerateBranch@124..161
-- CHECK-NEXT: Else@124..128 else
-- CHECK-NEXT: Label@129..131
-- CHECK-NEXT: DefiningName@129..130
-- CHECK-NEXT: Identifier@129..130 b
-- CHECK-NEXT: Colon@130..131 :
-- CHECK-NEXT: Generate@132..140 generate
-- CHECK-NEXT: GenerateStatementBody@145..161
-- CHECK-NEXT: ConcurrentStatements@145..152
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@145..152
-- CHECK-NEXT: SimpleName@145..146
-- CHECK-NEXT: Identifier@145..146 s
-- CHECK-NEXT: LessEqual@147..149 <=
-- CHECK-NEXT: Waveform@150..151
-- CHECK-NEXT: WaveformElement@150..151
-- CHECK-NEXT: SimpleName@150..151
-- CHECK-NEXT: Identifier@150..151 x
-- CHECK-NEXT: Semicolon@151..152 ;
-- CHECK-NEXT: End@155..158 end
-- CHECK-NEXT: ClosingName@159..160
-- CHECK-NEXT: Identifier@159..160 b
-- CHECK-NEXT: Semicolon@160..161 ;
-- CHECK-NEXT: End@164..167 end
-- CHECK-NEXT: Generate@168..176 generate
-- CHECK-NEXT: ClosingName@177..178
-- CHECK-NEXT: Identifier@177..178 g
-- CHECK-NEXT: Semicolon@178..179 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@182..189
-- CHECK-NEXT: SimpleName@182..183
-- CHECK-NEXT: Identifier@182..183 s
-- CHECK-NEXT: LessEqual@184..186 <=
-- CHECK-NEXT: Waveform@187..188
-- CHECK-NEXT: WaveformElement@187..188
-- CHECK-NEXT: SimpleName@187..188
-- CHECK-NEXT: Identifier@187..188 x
-- CHECK-NEXT: Semicolon@188..189 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:117..120: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
