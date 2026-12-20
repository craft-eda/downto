architecture a of e is
begin
  process begin
    with mode select s <= force in '1' when 1, '0' when others;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..118
-- CHECK-NEXT: SelectedForceAssignment@49..108
-- CHECK-NEXT: With@49..53 with
-- CHECK-NEXT: SimpleName@54..58
-- CHECK-NEXT: Identifier@54..58 mode
-- CHECK-NEXT: Select@59..65 select
-- CHECK-NEXT: SimpleName@66..67
-- CHECK-NEXT: Identifier@66..67 s
-- CHECK-NEXT: LessEqual@68..70 <=
-- CHECK-NEXT: Force@71..76 force
-- CHECK-NEXT: In@77..79 in
-- CHECK-NEXT: SelectedExpressions@80..107
-- CHECK-NEXT: SelectedExpression@80..90
-- CHECK-NEXT: Literal@80..83
-- CHECK-NEXT: CharacterLiteral@80..83 '1'
-- CHECK-NEXT: When@84..88 when
-- CHECK-NEXT: Choices@89..90
-- CHECK-NEXT: Literal@89..90
-- CHECK-NEXT: DecimalLiteral@89..90 1
-- CHECK-NEXT: Comma@90..91 ,
-- CHECK-NEXT: SelectedExpression@92..107
-- CHECK-NEXT: Literal@92..95
-- CHECK-NEXT: CharacterLiteral@92..95 '0'
-- CHECK-NEXT: When@96..100 when
-- CHECK-NEXT: Choices@101..107
-- CHECK-NEXT: Others@101..107 others
-- CHECK-NEXT: Semicolon@107..108 ;
-- CHECK-NEXT: WaitStatement@113..118
-- CHECK-NEXT: Wait@113..117 wait
-- CHECK-NEXT: Semicolon@117..118 ;
