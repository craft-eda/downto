architecture a of e is
begin
  process begin
    x := a b c;
    y := 2;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..82
-- CHECK-NEXT: SimpleVariableAssignment@49..60
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 x
-- CHECK-NEXT: Assign@51..53 :=
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 a
-- CHECK-NEXT: Error@56..59
-- CHECK-NEXT: Identifier@56..57 b
-- CHECK-NEXT: Identifier@58..59 c
-- CHECK-NEXT: Semicolon@59..60 ;
-- CHECK-NEXT: SimpleVariableAssignment@65..72
-- CHECK-NEXT: SimpleName@65..66
-- CHECK-NEXT: Identifier@65..66 y
-- CHECK-NEXT: Assign@67..69 :=
-- CHECK-NEXT: Literal@70..71
-- CHECK-NEXT: DecimalLiteral@70..71 2
-- CHECK-NEXT: Semicolon@71..72 ;
-- CHECK-NEXT: WaitStatement@77..82
-- CHECK-NEXT: Wait@77..81 wait
-- CHECK-NEXT: Semicolon@81..82 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:56..57: error[DT0101]: expected ';'
-- CHECK-NOT: error[
