architecture a of e is
begin
  process begin
    assert x = 1;
    assert ok report "failed: " & msg;
    assert false report "stop" severity failure;
    assert ready severity warning;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..195
-- CHECK-NEXT: AssertionStatement@49..62
-- CHECK-NEXT: Assert@49..55 assert
-- CHECK-NEXT: BinaryExpr@56..61
-- CHECK-NEXT: SimpleName@56..57
-- CHECK-NEXT: Identifier@56..57 x
-- CHECK-NEXT: Equal@58..59 =
-- CHECK-NEXT: Literal@60..61
-- CHECK-NEXT: DecimalLiteral@60..61 1
-- CHECK-NEXT: Semicolon@61..62 ;
-- CHECK-NEXT: AssertionStatement@67..101
-- CHECK-NEXT: Assert@67..73 assert
-- CHECK-NEXT: SimpleName@74..76
-- CHECK-NEXT: Identifier@74..76 ok
-- CHECK-NEXT: Report@77..83 report
-- CHECK-NEXT: BinaryExpr@84..100
-- CHECK-NEXT: Literal@84..94
-- CHECK-NEXT: StringLiteral@84..94 "failed: "
-- CHECK-NEXT: Ampersand@95..96 &
-- CHECK-NEXT: SimpleName@97..100
-- CHECK-NEXT: Identifier@97..100 msg
-- CHECK-NEXT: Semicolon@100..101 ;
-- CHECK-NEXT: AssertionStatement@106..150
-- CHECK-NEXT: Assert@106..112 assert
-- CHECK-NEXT: SimpleName@113..118
-- CHECK-NEXT: Identifier@113..118 false
-- CHECK-NEXT: Report@119..125 report
-- CHECK-NEXT: Literal@126..132
-- CHECK-NEXT: StringLiteral@126..132 "stop"
-- CHECK-NEXT: Severity@133..141 severity
-- CHECK-NEXT: SimpleName@142..149
-- CHECK-NEXT: Identifier@142..149 failure
-- CHECK-NEXT: Semicolon@149..150 ;
-- CHECK-NEXT: AssertionStatement@155..185
-- CHECK-NEXT: Assert@155..161 assert
-- CHECK-NEXT: SimpleName@162..167
-- CHECK-NEXT: Identifier@162..167 ready
-- CHECK-NEXT: Severity@168..176 severity
-- CHECK-NEXT: SimpleName@177..184
-- CHECK-NEXT: Identifier@177..184 warning
-- CHECK-NEXT: Semicolon@184..185 ;
-- CHECK-NEXT: WaitStatement@190..195
-- CHECK-NEXT: Wait@190..194 wait
-- CHECK-NEXT: Semicolon@194..195 ;
