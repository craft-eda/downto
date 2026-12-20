architecture a of e is
begin
  process
    variable v : integer;
  begin
    v := 1 when a else 2 when b else 3;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@77..122
-- CHECK-NEXT: ConditionalVariableAssignment@77..112
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 v
-- CHECK-NEXT: Assign@79..81 :=
-- CHECK-NEXT: ConditionalExpressions@82..111
-- CHECK-NEXT: ConditionalExpression@82..90
-- CHECK-NEXT: Literal@82..83
-- CHECK-NEXT: DecimalLiteral@82..83 1
-- CHECK-NEXT: When@84..88 when
-- CHECK-NEXT: SimpleName@89..90
-- CHECK-NEXT: Identifier@89..90 a
-- CHECK-NEXT: Else@91..95 else
-- CHECK-NEXT: ConditionalExpression@96..104
-- CHECK-NEXT: Literal@96..97
-- CHECK-NEXT: DecimalLiteral@96..97 2
-- CHECK-NEXT: When@98..102 when
-- CHECK-NEXT: SimpleName@103..104
-- CHECK-NEXT: Identifier@103..104 b
-- CHECK-NEXT: Else@105..109 else
-- CHECK-NEXT: ConditionalExpression@110..111
-- CHECK-NEXT: Literal@110..111
-- CHECK-NEXT: DecimalLiteral@110..111 3
-- CHECK-NEXT: Semicolon@111..112 ;
-- CHECK-NEXT: WaitStatement@117..122
-- CHECK-NEXT: Wait@117..121 wait
-- CHECK-NEXT: Semicolon@121..122 ;
