architecture a of e is
begin
  g: for i in 0 to 1 generate
    signal t : bit;
  begin
    t <= '1';
  end;
  end generate g;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..125
-- CHECK-NEXT: ForGenerate@31..125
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
-- CHECK-NEXT: DecimalLiteral@43..44 0
-- CHECK-NEXT: To@45..47 to
-- CHECK-NEXT: Literal@48..49
-- CHECK-NEXT: DecimalLiteral@48..49 1
-- CHECK-NEXT: Generate@50..58 generate
-- CHECK-NEXT: GenerateStatementBody@63..107
-- CHECK-NEXT: DeclarativePart@63..78
-- CHECK-NEXT: SignalDeclaration@63..78
-- CHECK-NEXT: Signal@63..69 signal
-- CHECK-NEXT: IdentifierList@70..71
-- CHECK-NEXT: DefiningName@70..71
-- CHECK-NEXT: Identifier@70..71 t
-- CHECK-NEXT: Colon@72..73 :
-- CHECK-NEXT: SubtypeIndication@74..77
-- CHECK-NEXT: SimpleName@74..77
-- CHECK-NEXT: Identifier@74..77 bit
-- CHECK-NEXT: Semicolon@77..78 ;
-- CHECK-NEXT: Begin@81..86 begin
-- CHECK-NEXT: ConcurrentStatements@91..100
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@91..100
-- CHECK-NEXT: SimpleName@91..92
-- CHECK-NEXT: Identifier@91..92 t
-- CHECK-NEXT: LessEqual@93..95 <=
-- CHECK-NEXT: Waveform@96..99
-- CHECK-NEXT: WaveformElement@96..99
-- CHECK-NEXT: Literal@96..99
-- CHECK-NEXT: CharacterLiteral@96..99 '1'
-- CHECK-NEXT: Semicolon@99..100 ;
-- CHECK-NEXT: End@103..106 end
-- CHECK-NEXT: Semicolon@106..107 ;
-- CHECK-NEXT: End@110..113 end
-- CHECK-NEXT: Generate@114..122 generate
-- CHECK-NEXT: ClosingName@123..124
-- CHECK-NEXT: Identifier@123..124 g
-- CHECK-NEXT: Semicolon@124..125 ;
