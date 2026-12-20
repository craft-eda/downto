architecture a of e is
begin
  process begin
    => 3 4;
    x := 1;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..78
-- CHECK-NEXT: Error@49..56
-- CHECK-NEXT: Arrow@49..51 =>
-- CHECK-NEXT: DecimalLiteral@52..53 3
-- CHECK-NEXT: DecimalLiteral@54..55 4
-- CHECK-NEXT: Semicolon@55..56 ;
-- CHECK-NEXT: SimpleVariableAssignment@61..68
-- CHECK-NEXT: SimpleName@61..62
-- CHECK-NEXT: Identifier@61..62 x
-- CHECK-NEXT: Assign@63..65 :=
-- CHECK-NEXT: Literal@66..67
-- CHECK-NEXT: DecimalLiteral@66..67 1
-- CHECK-NEXT: Semicolon@67..68 ;
-- CHECK-NEXT: WaitStatement@73..78
-- CHECK-NEXT: Wait@73..77 wait
-- CHECK-NEXT: Semicolon@77..78 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:49..51: error[DT0101]: expected a sequential statement
-- CHECK-NOT: error[
