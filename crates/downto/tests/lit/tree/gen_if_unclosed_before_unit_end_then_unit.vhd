entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: if true generate
    s <= x;
end a;
entity f is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@17..107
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
-- CHECK-NEXT: ConcurrentStatements@69..100
-- CHECK-NEXT: IfGenerate@69..100
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: IfGenerateBranch@72..100
-- CHECK-NEXT: If@72..74 if
-- CHECK-NEXT: SimpleName@75..79
-- CHECK-NEXT: Identifier@75..79 true
-- CHECK-NEXT: Generate@80..88 generate
-- CHECK-NEXT: GenerateStatementBody@93..100
-- CHECK-NEXT: ConcurrentStatements@93..100
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@93..100
-- CHECK-NEXT: SimpleName@93..94
-- CHECK-NEXT: Identifier@93..94 s
-- CHECK-NEXT: LessEqual@95..97 <=
-- CHECK-NEXT: Waveform@98..99
-- CHECK-NEXT: WaveformElement@98..99
-- CHECK-NEXT: SimpleName@98..99
-- CHECK-NEXT: Identifier@98..99 x
-- CHECK-NEXT: Semicolon@99..100 ;
-- CHECK-NEXT: End@100..100 missing
-- CHECK-NEXT: Generate@100..100 missing
-- CHECK-NEXT: Semicolon@100..100 missing
-- CHECK-NEXT: End@101..104 end
-- CHECK-NEXT: ClosingName@105..106
-- CHECK-NEXT: Identifier@105..106 a
-- CHECK-NEXT: Semicolon@106..107 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:100..100: error[DT0101]: expected 'end generate'
-- CHECK-NOT: error[
