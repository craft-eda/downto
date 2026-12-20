entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: case x generate
    when alt: '0' =>
      s <= x;
    end alt; end; end alt; end;
    when others =>
      s <= x;
  end generate g;
  s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: CaseGenerate@69..205
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: Case@72..76 case
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 x
-- CHECK-NEXT: Generate@79..87 generate
-- CHECK-NEXT: CaseGenerateAlternative@92..154
-- CHECK-NEXT: When@92..96 when
-- CHECK-NEXT: Label@97..101
-- CHECK-NEXT: DefiningName@97..100
-- CHECK-NEXT: Identifier@97..100 alt
-- CHECK-NEXT: Colon@100..101 :
-- CHECK-NEXT: Choices@102..105
-- CHECK-NEXT: Literal@102..105
-- CHECK-NEXT: CharacterLiteral@102..105 '0'
-- CHECK-NEXT: Arrow@106..108 =>
-- CHECK-NEXT: GenerateStatementBody@115..154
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
-- CHECK-NEXT: Error@136..154
-- CHECK-NEXT: End@136..139 end
-- CHECK-NEXT: Semicolon@139..140 ;
-- CHECK-NEXT: End@141..144 end
-- CHECK-NEXT: Identifier@145..148 alt
-- CHECK-NEXT: Semicolon@148..149 ;
-- CHECK-NEXT: End@150..153 end
-- CHECK-NEXT: Semicolon@153..154 ;
-- CHECK-NEXT: CaseGenerateAlternative@159..187
-- CHECK-NEXT: When@159..163 when
-- CHECK-NEXT: Choices@164..170
-- CHECK-NEXT: Others@164..170 others
-- CHECK-NEXT: Arrow@171..173 =>
-- CHECK-NEXT: GenerateStatementBody@180..187
-- CHECK-NEXT: ConcurrentStatements@180..187
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@180..187
-- CHECK-NEXT: SimpleName@180..181
-- CHECK-NEXT: Identifier@180..181 s
-- CHECK-NEXT: LessEqual@182..184 <=
-- CHECK-NEXT: Waveform@185..186
-- CHECK-NEXT: WaveformElement@185..186
-- CHECK-NEXT: SimpleName@185..186
-- CHECK-NEXT: Identifier@185..186 x
-- CHECK-NEXT: Semicolon@186..187 ;
-- CHECK-NEXT: End@190..193 end
-- CHECK-NEXT: Generate@194..202 generate
-- CHECK-NEXT: ClosingName@203..204
-- CHECK-NEXT: Identifier@203..204 g
-- CHECK-NEXT: Semicolon@204..205 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@208..215
-- CHECK-NEXT: SimpleName@208..209
-- CHECK-NEXT: Identifier@208..209 s
-- CHECK-NEXT: LessEqual@210..212 <=
-- CHECK-NEXT: Waveform@213..214
-- CHECK-NEXT: WaveformElement@213..214
-- CHECK-NEXT: SimpleName@213..214
-- CHECK-NEXT: Identifier@213..214 x
-- CHECK-NEXT: Semicolon@214..215 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:136..139: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
