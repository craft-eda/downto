architecture a of e is
begin
  process begin
    x := f(1)
    y := 2;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..80
-- CHECK-NEXT: SimpleVariableAssignment@49..58
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 x
-- CHECK-NEXT: Assign@51..53 :=
-- CHECK-NEXT: Application@54..58
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 f
-- CHECK-NEXT: AssociationList@55..58
-- CHECK-NEXT: LeftParen@55..56 (
-- CHECK-NEXT: AssociationElement@56..57
-- CHECK-NEXT: Literal@56..57
-- CHECK-NEXT: DecimalLiteral@56..57 1
-- CHECK-NEXT: RightParen@57..58 )
-- CHECK-NEXT: Semicolon@58..58 missing
-- CHECK-NEXT: SimpleVariableAssignment@63..70
-- CHECK-NEXT: SimpleName@63..64
-- CHECK-NEXT: Identifier@63..64 y
-- CHECK-NEXT: Assign@65..67 :=
-- CHECK-NEXT: Literal@68..69
-- CHECK-NEXT: DecimalLiteral@68..69 2
-- CHECK-NEXT: Semicolon@69..70 ;
-- CHECK-NEXT: WaitStatement@75..80
-- CHECK-NEXT: Wait@75..79 wait
-- CHECK-NEXT: Semicolon@79..80 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:58..58: error[DT0101]: expected ';'
-- CHECK-NOT: error[
