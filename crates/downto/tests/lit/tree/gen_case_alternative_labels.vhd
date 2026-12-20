architecture a of e is
begin
  g: case kind generate
    when small: 1 to 3 =>
      signal t : bit;
    begin
      t <= '1';
    end small;
    when large: others =>
    end large;
  end generate;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..198
-- CHECK-NEXT: CaseGenerate@31..198
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: Case@34..38 case
-- CHECK-NEXT: SimpleName@39..43
-- CHECK-NEXT: Identifier@39..43 kind
-- CHECK-NEXT: Generate@44..52 generate
-- CHECK-NEXT: CaseGenerateAlternative@57..141
-- CHECK-NEXT: When@57..61 when
-- CHECK-NEXT: Label@62..68
-- CHECK-NEXT: DefiningName@62..67
-- CHECK-NEXT: Identifier@62..67 small
-- CHECK-NEXT: Colon@67..68 :
-- CHECK-NEXT: Choices@69..75
-- CHECK-NEXT: RangeExpr@69..75
-- CHECK-NEXT: Literal@69..70
-- CHECK-NEXT: DecimalLiteral@69..70 1
-- CHECK-NEXT: To@71..73 to
-- CHECK-NEXT: Literal@74..75
-- CHECK-NEXT: DecimalLiteral@74..75 3
-- CHECK-NEXT: Arrow@76..78 =>
-- CHECK-NEXT: GenerateStatementBody@85..141
-- CHECK-NEXT: DeclarativePart@85..100
-- CHECK-NEXT: SignalDeclaration@85..100
-- CHECK-NEXT: Signal@85..91 signal
-- CHECK-NEXT: IdentifierList@92..93
-- CHECK-NEXT: DefiningName@92..93
-- CHECK-NEXT: Identifier@92..93 t
-- CHECK-NEXT: Colon@94..95 :
-- CHECK-NEXT: SubtypeIndication@96..99
-- CHECK-NEXT: SimpleName@96..99
-- CHECK-NEXT: Identifier@96..99 bit
-- CHECK-NEXT: Semicolon@99..100 ;
-- CHECK-NEXT: Begin@105..110 begin
-- CHECK-NEXT: ConcurrentStatements@117..126
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@117..126
-- CHECK-NEXT: SimpleName@117..118
-- CHECK-NEXT: Identifier@117..118 t
-- CHECK-NEXT: LessEqual@119..121 <=
-- CHECK-NEXT: Waveform@122..125
-- CHECK-NEXT: WaveformElement@122..125
-- CHECK-NEXT: Literal@122..125
-- CHECK-NEXT: CharacterLiteral@122..125 '1'
-- CHECK-NEXT: Semicolon@125..126 ;
-- CHECK-NEXT: End@131..134 end
-- CHECK-NEXT: ClosingName@135..140
-- CHECK-NEXT: Identifier@135..140 small
-- CHECK-NEXT: Semicolon@140..141 ;
-- CHECK-NEXT: CaseGenerateAlternative@146..182
-- CHECK-NEXT: When@146..150 when
-- CHECK-NEXT: Label@151..157
-- CHECK-NEXT: DefiningName@151..156
-- CHECK-NEXT: Identifier@151..156 large
-- CHECK-NEXT: Colon@156..157 :
-- CHECK-NEXT: Choices@158..164
-- CHECK-NEXT: Others@158..164 others
-- CHECK-NEXT: Arrow@165..167 =>
-- CHECK-NEXT: GenerateStatementBody@172..182
-- CHECK-NEXT: ConcurrentStatements@172..172
-- CHECK-NEXT: End@172..175 end
-- CHECK-NEXT: ClosingName@176..181
-- CHECK-NEXT: Identifier@176..181 large
-- CHECK-NEXT: Semicolon@181..182 ;
-- CHECK-NEXT: End@185..188 end
-- CHECK-NEXT: Generate@189..197 generate
-- CHECK-NEXT: Semicolon@197..198 ;
