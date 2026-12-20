architecture a of e is
begin
  process begin
    s <= force '1';
    s <= force in '0';
    p <= force out x;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..119
-- CHECK-NEXT: SimpleForceAssignment@49..64
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 s
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: Force@54..59 force
-- CHECK-NEXT: Literal@60..63
-- CHECK-NEXT: CharacterLiteral@60..63 '1'
-- CHECK-NEXT: Semicolon@63..64 ;
-- CHECK-NEXT: SimpleForceAssignment@69..87
-- CHECK-NEXT: SimpleName@69..70
-- CHECK-NEXT: Identifier@69..70 s
-- CHECK-NEXT: LessEqual@71..73 <=
-- CHECK-NEXT: Force@74..79 force
-- CHECK-NEXT: In@80..82 in
-- CHECK-NEXT: Literal@83..86
-- CHECK-NEXT: CharacterLiteral@83..86 '0'
-- CHECK-NEXT: Semicolon@86..87 ;
-- CHECK-NEXT: SimpleForceAssignment@92..109
-- CHECK-NEXT: SimpleName@92..93
-- CHECK-NEXT: Identifier@92..93 p
-- CHECK-NEXT: LessEqual@94..96 <=
-- CHECK-NEXT: Force@97..102 force
-- CHECK-NEXT: Out@103..106 out
-- CHECK-NEXT: SimpleName@107..108
-- CHECK-NEXT: Identifier@107..108 x
-- CHECK-NEXT: Semicolon@108..109 ;
-- CHECK-NEXT: WaitStatement@114..119
-- CHECK-NEXT: Wait@114..118 wait
-- CHECK-NEXT: Semicolon@118..119 ;
