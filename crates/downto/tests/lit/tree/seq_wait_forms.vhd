architecture a of e is
begin
  process begin
    wait;
    wait on clk, rst;
    wait until clk = '1';
    wait for 10 ns;
    wait on d until en for 5 ns;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..155
-- CHECK-NEXT: WaitStatement@49..54
-- CHECK-NEXT: Wait@49..53 wait
-- CHECK-NEXT: Semicolon@53..54 ;
-- CHECK-NEXT: WaitStatement@59..76
-- CHECK-NEXT: Wait@59..63 wait
-- CHECK-NEXT: SensitivityClause@64..75
-- CHECK-NEXT: On@64..66 on
-- CHECK-NEXT: SensitivityList@67..75
-- CHECK-NEXT: SimpleName@67..70
-- CHECK-NEXT: Identifier@67..70 clk
-- CHECK-NEXT: Comma@70..71 ,
-- CHECK-NEXT: SimpleName@72..75
-- CHECK-NEXT: Identifier@72..75 rst
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NEXT: WaitStatement@81..102
-- CHECK-NEXT: Wait@81..85 wait
-- CHECK-NEXT: ConditionClause@86..101
-- CHECK-NEXT: Until@86..91 until
-- CHECK-NEXT: BinaryExpr@92..101
-- CHECK-NEXT: SimpleName@92..95
-- CHECK-NEXT: Identifier@92..95 clk
-- CHECK-NEXT: Equal@96..97 =
-- CHECK-NEXT: Literal@98..101
-- CHECK-NEXT: CharacterLiteral@98..101 '1'
-- CHECK-NEXT: Semicolon@101..102 ;
-- CHECK-NEXT: WaitStatement@107..122
-- CHECK-NEXT: Wait@107..111 wait
-- CHECK-NEXT: TimeoutClause@112..121
-- CHECK-NEXT: For@112..115 for
-- CHECK-NEXT: PhysicalLiteral@116..121
-- CHECK-NEXT: DecimalLiteral@116..118 10
-- CHECK-NEXT: SimpleName@119..121
-- CHECK-NEXT: Identifier@119..121 ns
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NEXT: WaitStatement@127..155
-- CHECK-NEXT: Wait@127..131 wait
-- CHECK-NEXT: SensitivityClause@132..136
-- CHECK-NEXT: On@132..134 on
-- CHECK-NEXT: SensitivityList@135..136
-- CHECK-NEXT: SimpleName@135..136
-- CHECK-NEXT: Identifier@135..136 d
-- CHECK-NEXT: ConditionClause@137..145
-- CHECK-NEXT: Until@137..142 until
-- CHECK-NEXT: SimpleName@143..145
-- CHECK-NEXT: Identifier@143..145 en
-- CHECK-NEXT: TimeoutClause@146..154
-- CHECK-NEXT: For@146..149 for
-- CHECK-NEXT: PhysicalLiteral@150..154
-- CHECK-NEXT: DecimalLiteral@150..151 5
-- CHECK-NEXT: SimpleName@152..154
-- CHECK-NEXT: Identifier@152..154 ns
-- CHECK-NEXT: Semicolon@154..155 ;
