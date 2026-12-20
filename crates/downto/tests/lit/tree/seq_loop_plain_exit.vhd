architecture a of e is
begin
  process begin
    loop
      exit when done;
      wait until clk = '1';
    end loop;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..117
-- CHECK-NEXT: LoopStatement@49..117
-- CHECK-NEXT: Loop@49..53 loop
-- CHECK-NEXT: SequentialStatements@60..103
-- CHECK-NEXT: ExitStatement@60..75
-- CHECK-NEXT: Exit@60..64 exit
-- CHECK-NEXT: When@65..69 when
-- CHECK-NEXT: SimpleName@70..74
-- CHECK-NEXT: Identifier@70..74 done
-- CHECK-NEXT: Semicolon@74..75 ;
-- CHECK-NEXT: WaitStatement@82..103
-- CHECK-NEXT: Wait@82..86 wait
-- CHECK-NEXT: ConditionClause@87..102
-- CHECK-NEXT: Until@87..92 until
-- CHECK-NEXT: BinaryExpr@93..102
-- CHECK-NEXT: SimpleName@93..96
-- CHECK-NEXT: Identifier@93..96 clk
-- CHECK-NEXT: Equal@97..98 =
-- CHECK-NEXT: Literal@99..102
-- CHECK-NEXT: CharacterLiteral@99..102 '1'
-- CHECK-NEXT: Semicolon@102..103 ;
-- CHECK-NEXT: End@108..111 end
-- CHECK-NEXT: Loop@112..116 loop
-- CHECK-NEXT: Semicolon@116..117 ;
