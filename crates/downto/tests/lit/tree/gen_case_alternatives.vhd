architecture a of e is
begin
  g: case width generate
    when 8 =>
      y <= a;
    when 16 | 32 =>
      y <= b;
    when others =>
      y <= c;
  end generate g;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..166
-- CHECK-NEXT: CaseGenerate@31..166
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: Case@34..38 case
-- CHECK-NEXT: SimpleName@39..44
-- CHECK-NEXT: Identifier@39..44 width
-- CHECK-NEXT: Generate@45..53 generate
-- CHECK-NEXT: CaseGenerateAlternative@58..81
-- CHECK-NEXT: When@58..62 when
-- CHECK-NEXT: Choices@63..64
-- CHECK-NEXT: Literal@63..64
-- CHECK-NEXT: DecimalLiteral@63..64 8
-- CHECK-NEXT: Arrow@65..67 =>
-- CHECK-NEXT: GenerateStatementBody@74..81
-- CHECK-NEXT: ConcurrentStatements@74..81
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@74..81
-- CHECK-NEXT: SimpleName@74..75
-- CHECK-NEXT: Identifier@74..75 y
-- CHECK-NEXT: LessEqual@76..78 <=
-- CHECK-NEXT: Waveform@79..80
-- CHECK-NEXT: WaveformElement@79..80
-- CHECK-NEXT: SimpleName@79..80
-- CHECK-NEXT: Identifier@79..80 a
-- CHECK-NEXT: Semicolon@80..81 ;
-- CHECK-NEXT: CaseGenerateAlternative@86..115
-- CHECK-NEXT: When@86..90 when
-- CHECK-NEXT: Choices@91..98
-- CHECK-NEXT: Literal@91..93
-- CHECK-NEXT: DecimalLiteral@91..93 16
-- CHECK-NEXT: Bar@94..95 |
-- CHECK-NEXT: Literal@96..98
-- CHECK-NEXT: DecimalLiteral@96..98 32
-- CHECK-NEXT: Arrow@99..101 =>
-- CHECK-NEXT: GenerateStatementBody@108..115
-- CHECK-NEXT: ConcurrentStatements@108..115
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@108..115
-- CHECK-NEXT: SimpleName@108..109
-- CHECK-NEXT: Identifier@108..109 y
-- CHECK-NEXT: LessEqual@110..112 <=
-- CHECK-NEXT: Waveform@113..114
-- CHECK-NEXT: WaveformElement@113..114
-- CHECK-NEXT: SimpleName@113..114
-- CHECK-NEXT: Identifier@113..114 b
-- CHECK-NEXT: Semicolon@114..115 ;
-- CHECK-NEXT: CaseGenerateAlternative@120..148
-- CHECK-NEXT: When@120..124 when
-- CHECK-NEXT: Choices@125..131
-- CHECK-NEXT: Others@125..131 others
-- CHECK-NEXT: Arrow@132..134 =>
-- CHECK-NEXT: GenerateStatementBody@141..148
-- CHECK-NEXT: ConcurrentStatements@141..148
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@141..148
-- CHECK-NEXT: SimpleName@141..142
-- CHECK-NEXT: Identifier@141..142 y
-- CHECK-NEXT: LessEqual@143..145 <=
-- CHECK-NEXT: Waveform@146..147
-- CHECK-NEXT: WaveformElement@146..147
-- CHECK-NEXT: SimpleName@146..147
-- CHECK-NEXT: Identifier@146..147 c
-- CHECK-NEXT: Semicolon@147..148 ;
-- CHECK-NEXT: End@151..154 end
-- CHECK-NEXT: Generate@155..163 generate
-- CHECK-NEXT: ClosingName@164..165
-- CHECK-NEXT: Identifier@164..165 g
-- CHECK-NEXT: Semicolon@165..166 ;
