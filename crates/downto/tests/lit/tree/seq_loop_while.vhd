architecture a of e is
begin
  process begin
    count: while n < 10 loop
      n := n + 1;
    end loop count;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..121
-- CHECK-NEXT: LoopStatement@49..111
-- CHECK-NEXT: Label@49..55
-- CHECK-NEXT: DefiningName@49..54
-- CHECK-NEXT: Identifier@49..54 count
-- CHECK-NEXT: Colon@54..55 :
-- CHECK-NEXT: IterationScheme@56..68
-- CHECK-NEXT: While@56..61 while
-- CHECK-NEXT: BinaryExpr@62..68
-- CHECK-NEXT: SimpleName@62..63
-- CHECK-NEXT: Identifier@62..63 n
-- CHECK-NEXT: Less@64..65 <
-- CHECK-NEXT: Literal@66..68
-- CHECK-NEXT: DecimalLiteral@66..68 10
-- CHECK-NEXT: Loop@69..73 loop
-- CHECK-NEXT: SequentialStatements@80..91
-- CHECK-NEXT: SimpleVariableAssignment@80..91
-- CHECK-NEXT: SimpleName@80..81
-- CHECK-NEXT: Identifier@80..81 n
-- CHECK-NEXT: Assign@82..84 :=
-- CHECK-NEXT: BinaryExpr@85..90
-- CHECK-NEXT: SimpleName@85..86
-- CHECK-NEXT: Identifier@85..86 n
-- CHECK-NEXT: Plus@87..88 +
-- CHECK-NEXT: Literal@89..90
-- CHECK-NEXT: DecimalLiteral@89..90 1
-- CHECK-NEXT: Semicolon@90..91 ;
-- CHECK-NEXT: End@96..99 end
-- CHECK-NEXT: Loop@100..104 loop
-- CHECK-NEXT: ClosingName@105..110
-- CHECK-NEXT: Identifier@105..110 count
-- CHECK-NEXT: Semicolon@110..111 ;
-- CHECK-NEXT: WaitStatement@116..121
-- CHECK-NEXT: Wait@116..120 wait
-- CHECK-NEXT: Semicolon@120..121 ;
