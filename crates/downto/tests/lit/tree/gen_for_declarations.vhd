architecture a of e is
begin
  g: for i in v'range generate
    signal t : bit;
    constant k : natural := i * 2;
  begin
    t <= v(i);
  end generate;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..153
-- CHECK-NEXT: ForGenerate@31..153
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: For@34..37 for
-- CHECK-NEXT: ParameterSpecification@38..50
-- CHECK-NEXT: DefiningName@38..39
-- CHECK-NEXT: Identifier@38..39 i
-- CHECK-NEXT: In@40..42 in
-- CHECK-NEXT: AttributeName@43..50
-- CHECK-NEXT: SimpleName@43..44
-- CHECK-NEXT: Identifier@43..44 v
-- CHECK-NEXT: Tick@44..45 '
-- CHECK-NEXT: Range@45..50 range
-- CHECK-NEXT: Generate@51..59 generate
-- CHECK-NEXT: GenerateStatementBody@64..137
-- CHECK-NEXT: DeclarativePart@64..114
-- CHECK-NEXT: SignalDeclaration@64..79
-- CHECK-NEXT: Signal@64..70 signal
-- CHECK-NEXT: IdentifierList@71..72
-- CHECK-NEXT: DefiningName@71..72
-- CHECK-NEXT: Identifier@71..72 t
-- CHECK-NEXT: Colon@73..74 :
-- CHECK-NEXT: SubtypeIndication@75..78
-- CHECK-NEXT: SimpleName@75..78
-- CHECK-NEXT: Identifier@75..78 bit
-- CHECK-NEXT: Semicolon@78..79 ;
-- CHECK-NEXT: ConstantDeclaration@84..114
-- CHECK-NEXT: Constant@84..92 constant
-- CHECK-NEXT: IdentifierList@93..94
-- CHECK-NEXT: DefiningName@93..94
-- CHECK-NEXT: Identifier@93..94 k
-- CHECK-NEXT: Colon@95..96 :
-- CHECK-NEXT: SubtypeIndication@97..104
-- CHECK-NEXT: SimpleName@97..104
-- CHECK-NEXT: Identifier@97..104 natural
-- CHECK-NEXT: Assign@105..107 :=
-- CHECK-NEXT: BinaryExpr@108..113
-- CHECK-NEXT: SimpleName@108..109
-- CHECK-NEXT: Identifier@108..109 i
-- CHECK-NEXT: Star@110..111 *
-- CHECK-NEXT: Literal@112..113
-- CHECK-NEXT: DecimalLiteral@112..113 2
-- CHECK-NEXT: Semicolon@113..114 ;
-- CHECK-NEXT: Begin@117..122 begin
-- CHECK-NEXT: ConcurrentStatements@127..137
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@127..137
-- CHECK-NEXT: SimpleName@127..128
-- CHECK-NEXT: Identifier@127..128 t
-- CHECK-NEXT: LessEqual@129..131 <=
-- CHECK-NEXT: Waveform@132..136
-- CHECK-NEXT: WaveformElement@132..136
-- CHECK-NEXT: Application@132..136
-- CHECK-NEXT: SimpleName@132..133
-- CHECK-NEXT: Identifier@132..133 v
-- CHECK-NEXT: AssociationList@133..136
-- CHECK-NEXT: LeftParen@133..134 (
-- CHECK-NEXT: AssociationElement@134..135
-- CHECK-NEXT: SimpleName@134..135
-- CHECK-NEXT: Identifier@134..135 i
-- CHECK-NEXT: RightParen@135..136 )
-- CHECK-NEXT: Semicolon@136..137 ;
-- CHECK-NEXT: End@140..143 end
-- CHECK-NEXT: Generate@144..152 generate
-- CHECK-NEXT: Semicolon@152..153 ;
