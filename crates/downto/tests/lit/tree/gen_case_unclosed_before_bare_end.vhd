entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: case 1 generate
    when others => s <= x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@17..119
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
-- CHECK-NEXT: ConcurrentStatements@69..114
-- CHECK-NEXT: CaseGenerate@69..114
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: Case@72..76 case
-- CHECK-NEXT: Literal@77..78
-- CHECK-NEXT: DecimalLiteral@77..78 1
-- CHECK-NEXT: Generate@79..87 generate
-- CHECK-NEXT: CaseGenerateAlternative@92..114
-- CHECK-NEXT: When@92..96 when
-- CHECK-NEXT: Choices@97..103
-- CHECK-NEXT: Others@97..103 others
-- CHECK-NEXT: Arrow@104..106 =>
-- CHECK-NEXT: GenerateStatementBody@107..114
-- CHECK-NEXT: ConcurrentStatements@107..114
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@107..114
-- CHECK-NEXT: SimpleName@107..108
-- CHECK-NEXT: Identifier@107..108 s
-- CHECK-NEXT: LessEqual@109..111 <=
-- CHECK-NEXT: Waveform@112..113
-- CHECK-NEXT: WaveformElement@112..113
-- CHECK-NEXT: SimpleName@112..113
-- CHECK-NEXT: Identifier@112..113 x
-- CHECK-NEXT: Semicolon@113..114 ;
-- CHECK-NEXT: End@114..114 missing
-- CHECK-NEXT: Generate@114..114 missing
-- CHECK-NEXT: Semicolon@114..114 missing
-- CHECK-NEXT: End@115..118 end
-- CHECK-NEXT: Semicolon@118..119 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:114..114: error[DT0101]: expected 'end generate'
-- CHECK-NOT: error[
