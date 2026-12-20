entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: for i in 0 to 1 generate
    s <= x;
end a;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@17..115
-- CHECK-NEXT: Architecture@17..29 architecture
-- CHECK-NEXT: DefiningName@30..31
-- CHECK-NEXT: Identifier@30..31 a
-- CHECK-NEXT: Of@32..34 of
-- CHECK-NEXT: SimpleName@35..36
-- CHECK-NEXT: Identifier@35..36 e
-- CHECK-NEXT: Is@37..39 is
-- CHECK-NEXT: DeclarativePart@42..60
-- CHECK-NEXT: SignalDeclaration@42..60
-- CHECK-NEXT: Signal@42..48 signal
-- CHECK-NEXT: IdentifierList@49..53
-- CHECK-NEXT: DefiningName@49..50
-- CHECK-NEXT: Identifier@49..50 s
-- CHECK-NEXT: Comma@50..51 ,
-- CHECK-NEXT: DefiningName@52..53
-- CHECK-NEXT: Identifier@52..53 x
-- CHECK-NEXT: Colon@54..55 :
-- CHECK-NEXT: SubtypeIndication@56..59
-- CHECK-NEXT: SimpleName@56..59
-- CHECK-NEXT: Identifier@56..59 bit
-- CHECK-NEXT: Semicolon@59..60 ;
-- CHECK-NEXT: Begin@61..66 begin
-- CHECK-NEXT: ConcurrentStatements@69..108
-- CHECK-NEXT: ForGenerate@69..108
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: For@72..75 for
-- CHECK-NEXT: ParameterSpecification@76..87
-- CHECK-NEXT: DefiningName@76..77
-- CHECK-NEXT: Identifier@76..77 i
-- CHECK-NEXT: In@78..80 in
-- CHECK-NEXT: RangeExpr@81..87
-- CHECK-NEXT: Literal@81..82
-- CHECK-NEXT: DecimalLiteral@81..82 0
-- CHECK-NEXT: To@83..85 to
-- CHECK-NEXT: Literal@86..87
-- CHECK-NEXT: DecimalLiteral@86..87 1
-- CHECK-NEXT: Generate@88..96 generate
-- CHECK-NEXT: GenerateStatementBody@101..108
-- CHECK-NEXT: ConcurrentStatements@101..108
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@101..108
-- CHECK-NEXT: SimpleName@101..102
-- CHECK-NEXT: Identifier@101..102 s
-- CHECK-NEXT: LessEqual@103..105 <=
-- CHECK-NEXT: Waveform@106..107
-- CHECK-NEXT: WaveformElement@106..107
-- CHECK-NEXT: SimpleName@106..107
-- CHECK-NEXT: Identifier@106..107 x
-- CHECK-NEXT: Semicolon@107..108 ;
-- CHECK-NEXT: End@108..108 missing
-- CHECK-NEXT: Generate@108..108 missing
-- CHECK-NEXT: Semicolon@108..108 missing
-- CHECK-NEXT: End@109..112 end
-- CHECK-NEXT: ClosingName@113..114
-- CHECK-NEXT: Identifier@113..114 a
-- CHECK-NEXT: Semicolon@114..115 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:108..108: error[DT0101]: expected 'end generate'
-- CHECK-NOT: error[
