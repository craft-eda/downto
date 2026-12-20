architecture a of e is
begin
  process begin
    s <= force '1' when hold else '0';
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..93
-- CHECK-NEXT: ConditionalForceAssignment@49..83
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 s
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: Force@54..59 force
-- CHECK-NEXT: ConditionalExpressions@60..82
-- CHECK-NEXT: ConditionalExpression@60..73
-- CHECK-NEXT: Literal@60..63
-- CHECK-NEXT: CharacterLiteral@60..63 '1'
-- CHECK-NEXT: When@64..68 when
-- CHECK-NEXT: SimpleName@69..73
-- CHECK-NEXT: Identifier@69..73 hold
-- CHECK-NEXT: Else@74..78 else
-- CHECK-NEXT: ConditionalExpression@79..82
-- CHECK-NEXT: Literal@79..82
-- CHECK-NEXT: CharacterLiteral@79..82 '0'
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: WaitStatement@88..93
-- CHECK-NEXT: Wait@88..92 wait
-- CHECK-NEXT: Semicolon@92..93 ;
