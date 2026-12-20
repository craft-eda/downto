entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: case x generate
    when alt: '0' =>
      s <= x;
    end alt; end;
    when others =>
      s <= x;
  end generate g;
  s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: CaseGenerate@69..191
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: Case@72..76 case
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 x
-- CHECK-NEXT: Generate@79..87 generate
-- CHECK-NEXT: CaseGenerateAlternative@92..140
-- CHECK-NEXT: When@92..96 when
-- CHECK-NEXT: Label@97..101
-- CHECK-NEXT: DefiningName@97..100
-- CHECK-NEXT: Identifier@97..100 alt
-- CHECK-NEXT: Colon@100..101 :
-- CHECK-NEXT: Choices@102..105
-- CHECK-NEXT: Literal@102..105
-- CHECK-NEXT: CharacterLiteral@102..105 '0'
-- CHECK-NEXT: Arrow@106..108 =>
-- CHECK-NEXT: GenerateStatementBody@115..140
-- CHECK-NEXT: ConcurrentStatements@115..122
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@115..122
-- CHECK-NEXT: SimpleName@115..116
-- CHECK-NEXT: Identifier@115..116 s
-- CHECK-NEXT: LessEqual@117..119 <=
-- CHECK-NEXT: Waveform@120..121
-- CHECK-NEXT: WaveformElement@120..121
-- CHECK-NEXT: SimpleName@120..121
-- CHECK-NEXT: Identifier@120..121 x
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NEXT: End@127..130 end
-- CHECK-NEXT: ClosingName@131..134
-- CHECK-NEXT: Identifier@131..134 alt
-- CHECK-NEXT: Semicolon@134..135 ;
-- CHECK-NEXT: Error@136..140
-- CHECK-NEXT: End@136..139 end
-- CHECK-NEXT: Semicolon@139..140 ;
-- CHECK-NEXT: CaseGenerateAlternative@145..173
-- CHECK-NEXT: When@145..149 when
-- CHECK-NEXT: Choices@150..156
-- CHECK-NEXT: Others@150..156 others
-- CHECK-NEXT: Arrow@157..159 =>
-- CHECK-NEXT: GenerateStatementBody@166..173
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
-- CHECK-NEXT: Generate@180..188 generate
-- CHECK-NEXT: ClosingName@189..190
-- CHECK-NEXT: Identifier@189..190 g
-- CHECK-NEXT: Semicolon@190..191 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@194..201
-- CHECK-NEXT: SimpleName@194..195
-- CHECK-NEXT: Identifier@194..195 s
-- CHECK-NEXT: LessEqual@196..198 <=
-- CHECK-NEXT: Waveform@199..200
-- CHECK-NEXT: WaveformElement@199..200
-- CHECK-NEXT: SimpleName@199..200
-- CHECK-NEXT: Identifier@199..200 x
-- CHECK-NEXT: Semicolon@200..201 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:136..139: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
