architecture a of e is
begin
  g: for i in 1 to 2 generate
  begin
    y(i) <= '0';
  end generate;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..99
-- CHECK-NEXT: ForGenerate@31..99
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: For@34..37 for
-- CHECK-NEXT: ParameterSpecification@38..49
-- CHECK-NEXT: DefiningName@38..39
-- CHECK-NEXT: Identifier@38..39 i
-- CHECK-NEXT: In@40..42 in
-- CHECK-NEXT: RangeExpr@43..49
-- CHECK-NEXT: Literal@43..44
-- CHECK-NEXT: DecimalLiteral@43..44 1
-- CHECK-NEXT: To@45..47 to
-- CHECK-NEXT: Literal@48..49
-- CHECK-NEXT: DecimalLiteral@48..49 2
-- CHECK-NEXT: Generate@50..58 generate
-- CHECK-NEXT: GenerateStatementBody@61..83
-- CHECK-NEXT: DeclarativePart@61..61
-- CHECK-NEXT: Begin@61..66 begin
-- CHECK-NEXT: ConcurrentStatements@71..83
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@71..83
-- CHECK-NEXT: Application@71..75
-- CHECK-NEXT: SimpleName@71..72
-- CHECK-NEXT: Identifier@71..72 y
-- CHECK-NEXT: AssociationList@72..75
-- CHECK-NEXT: LeftParen@72..73 (
-- CHECK-NEXT: AssociationElement@73..74
-- CHECK-NEXT: SimpleName@73..74
-- CHECK-NEXT: Identifier@73..74 i
-- CHECK-NEXT: RightParen@74..75 )
-- CHECK-NEXT: LessEqual@76..78 <=
-- CHECK-NEXT: Waveform@79..82
-- CHECK-NEXT: WaveformElement@79..82
-- CHECK-NEXT: Literal@79..82
-- CHECK-NEXT: CharacterLiteral@79..82 '0'
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: End@86..89 end
-- CHECK-NEXT: Generate@90..98 generate
-- CHECK-NEXT: Semicolon@98..99 ;
