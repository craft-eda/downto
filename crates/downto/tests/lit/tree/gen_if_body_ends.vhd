architecture a of e is
begin
  g: if one: w > 8 generate
    signal z : bit;
  begin
    z <= '1';
  end one;
  elsif w > 4 generate
  begin
  end;
  else two: generate
  end two;
  end generate;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..195
-- CHECK-NEXT: IfGenerate@31..195
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: IfGenerateBranch@34..109
-- CHECK-NEXT: If@34..36 if
-- CHECK-NEXT: Label@37..41
-- CHECK-NEXT: DefiningName@37..40
-- CHECK-NEXT: Identifier@37..40 one
-- CHECK-NEXT: Colon@40..41 :
-- CHECK-NEXT: BinaryExpr@42..47
-- CHECK-NEXT: SimpleName@42..43
-- CHECK-NEXT: Identifier@42..43 w
-- CHECK-NEXT: Greater@44..45 >
-- CHECK-NEXT: Literal@46..47
-- CHECK-NEXT: DecimalLiteral@46..47 8
-- CHECK-NEXT: Generate@48..56 generate
-- CHECK-NEXT: GenerateStatementBody@61..109
-- CHECK-NEXT: DeclarativePart@61..76
-- CHECK-NEXT: SignalDeclaration@61..76
-- CHECK-NEXT: Signal@61..67 signal
-- CHECK-NEXT: IdentifierList@68..69
-- CHECK-NEXT: DefiningName@68..69
-- CHECK-NEXT: Identifier@68..69 z
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: SubtypeIndication@72..75
-- CHECK-NEXT: SimpleName@72..75
-- CHECK-NEXT: Identifier@72..75 bit
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NEXT: Begin@79..84 begin
-- CHECK-NEXT: ConcurrentStatements@89..98
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@89..98
-- CHECK-NEXT: SimpleName@89..90
-- CHECK-NEXT: Identifier@89..90 z
-- CHECK-NEXT: LessEqual@91..93 <=
-- CHECK-NEXT: Waveform@94..97
-- CHECK-NEXT: WaveformElement@94..97
-- CHECK-NEXT: Literal@94..97
-- CHECK-NEXT: CharacterLiteral@94..97 '1'
-- CHECK-NEXT: Semicolon@97..98 ;
-- CHECK-NEXT: End@101..104 end
-- CHECK-NEXT: ClosingName@105..108
-- CHECK-NEXT: Identifier@105..108 one
-- CHECK-NEXT: Semicolon@108..109 ;
-- CHECK-NEXT: IfGenerateBranch@112..147
-- CHECK-NEXT: Elsif@112..117 elsif
-- CHECK-NEXT: BinaryExpr@118..123
-- CHECK-NEXT: SimpleName@118..119
-- CHECK-NEXT: Identifier@118..119 w
-- CHECK-NEXT: Greater@120..121 >
-- CHECK-NEXT: Literal@122..123
-- CHECK-NEXT: DecimalLiteral@122..123 4
-- CHECK-NEXT: Generate@124..132 generate
-- CHECK-NEXT: GenerateStatementBody@135..147
-- CHECK-NEXT: DeclarativePart@135..135
-- CHECK-NEXT: Begin@135..140 begin
-- CHECK-NEXT: ConcurrentStatements@143..143
-- CHECK-NEXT: End@143..146 end
-- CHECK-NEXT: Semicolon@146..147 ;
-- CHECK-NEXT: IfGenerateBranch@150..179
-- CHECK-NEXT: Else@150..154 else
-- CHECK-NEXT: Label@155..159
-- CHECK-NEXT: DefiningName@155..158
-- CHECK-NEXT: Identifier@155..158 two
-- CHECK-NEXT: Colon@158..159 :
-- CHECK-NEXT: Generate@160..168 generate
-- CHECK-NEXT: GenerateStatementBody@171..179
-- CHECK-NEXT: ConcurrentStatements@171..171
-- CHECK-NEXT: End@171..174 end
-- CHECK-NEXT: ClosingName@175..178
-- CHECK-NEXT: Identifier@175..178 two
-- CHECK-NEXT: Semicolon@178..179 ;
-- CHECK-NEXT: End@182..185 end
-- CHECK-NEXT: Generate@186..194 generate
-- CHECK-NEXT: Semicolon@194..195 ;
