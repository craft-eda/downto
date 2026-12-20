architecture a of e is
begin
  g: if fast: mode = 0 generate
    y <= a;
  elsif slow: mode = 1 generate
    y <= b;
  elsif mode = 2 generate
    y <= c;
  else other: generate
    y <= '0';
  end generate g;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..209
-- CHECK-NEXT: IfGenerate@31..209
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: IfGenerateBranch@34..72
-- CHECK-NEXT: If@34..36 if
-- CHECK-NEXT: Label@37..42
-- CHECK-NEXT: DefiningName@37..41
-- CHECK-NEXT: Identifier@37..41 fast
-- CHECK-NEXT: Colon@41..42 :
-- CHECK-NEXT: BinaryExpr@43..51
-- CHECK-NEXT: SimpleName@43..47
-- CHECK-NEXT: Identifier@43..47 mode
-- CHECK-NEXT: Equal@48..49 =
-- CHECK-NEXT: Literal@50..51
-- CHECK-NEXT: DecimalLiteral@50..51 0
-- CHECK-NEXT: Generate@52..60 generate
-- CHECK-NEXT: GenerateStatementBody@65..72
-- CHECK-NEXT: ConcurrentStatements@65..72
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@65..72
-- CHECK-NEXT: SimpleName@65..66
-- CHECK-NEXT: Identifier@65..66 y
-- CHECK-NEXT: LessEqual@67..69 <=
-- CHECK-NEXT: Waveform@70..71
-- CHECK-NEXT: WaveformElement@70..71
-- CHECK-NEXT: SimpleName@70..71
-- CHECK-NEXT: Identifier@70..71 a
-- CHECK-NEXT: Semicolon@71..72 ;
-- CHECK-NEXT: IfGenerateBranch@75..116
-- CHECK-NEXT: Elsif@75..80 elsif
-- CHECK-NEXT: Label@81..86
-- CHECK-NEXT: DefiningName@81..85
-- CHECK-NEXT: Identifier@81..85 slow
-- CHECK-NEXT: Colon@85..86 :
-- CHECK-NEXT: BinaryExpr@87..95
-- CHECK-NEXT: SimpleName@87..91
-- CHECK-NEXT: Identifier@87..91 mode
-- CHECK-NEXT: Equal@92..93 =
-- CHECK-NEXT: Literal@94..95
-- CHECK-NEXT: DecimalLiteral@94..95 1
-- CHECK-NEXT: Generate@96..104 generate
-- CHECK-NEXT: GenerateStatementBody@109..116
-- CHECK-NEXT: ConcurrentStatements@109..116
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@109..116
-- CHECK-NEXT: SimpleName@109..110
-- CHECK-NEXT: Identifier@109..110 y
-- CHECK-NEXT: LessEqual@111..113 <=
-- CHECK-NEXT: Waveform@114..115
-- CHECK-NEXT: WaveformElement@114..115
-- CHECK-NEXT: SimpleName@114..115
-- CHECK-NEXT: Identifier@114..115 b
-- CHECK-NEXT: Semicolon@115..116 ;
-- CHECK-NEXT: IfGenerateBranch@119..154
-- CHECK-NEXT: Elsif@119..124 elsif
-- CHECK-NEXT: BinaryExpr@125..133
-- CHECK-NEXT: SimpleName@125..129
-- CHECK-NEXT: Identifier@125..129 mode
-- CHECK-NEXT: Equal@130..131 =
-- CHECK-NEXT: Literal@132..133
-- CHECK-NEXT: DecimalLiteral@132..133 2
-- CHECK-NEXT: Generate@134..142 generate
-- CHECK-NEXT: GenerateStatementBody@147..154
-- CHECK-NEXT: ConcurrentStatements@147..154
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@147..154
-- CHECK-NEXT: SimpleName@147..148
-- CHECK-NEXT: Identifier@147..148 y
-- CHECK-NEXT: LessEqual@149..151 <=
-- CHECK-NEXT: Waveform@152..153
-- CHECK-NEXT: WaveformElement@152..153
-- CHECK-NEXT: SimpleName@152..153
-- CHECK-NEXT: Identifier@152..153 c
-- CHECK-NEXT: Semicolon@153..154 ;
-- CHECK-NEXT: IfGenerateBranch@157..191
-- CHECK-NEXT: Else@157..161 else
-- CHECK-NEXT: Label@162..168
-- CHECK-NEXT: DefiningName@162..167
-- CHECK-NEXT: Identifier@162..167 other
-- CHECK-NEXT: Colon@167..168 :
-- CHECK-NEXT: Generate@169..177 generate
-- CHECK-NEXT: GenerateStatementBody@182..191
-- CHECK-NEXT: ConcurrentStatements@182..191
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@182..191
-- CHECK-NEXT: SimpleName@182..183
-- CHECK-NEXT: Identifier@182..183 y
-- CHECK-NEXT: LessEqual@184..186 <=
-- CHECK-NEXT: Waveform@187..190
-- CHECK-NEXT: WaveformElement@187..190
-- CHECK-NEXT: Literal@187..190
-- CHECK-NEXT: CharacterLiteral@187..190 '0'
-- CHECK-NEXT: Semicolon@190..191 ;
-- CHECK-NEXT: End@194..197 end
-- CHECK-NEXT: Generate@198..206 generate
-- CHECK-NEXT: ClosingName@207..208
-- CHECK-NEXT: Identifier@207..208 g
-- CHECK-NEXT: Semicolon@208..209 ;
