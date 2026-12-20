architecture a of e is
begin
  process begin
    x := 1;
    end if;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..78
-- CHECK-NEXT: SimpleVariableAssignment@49..56
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 x
-- CHECK-NEXT: Assign@51..53 :=
-- CHECK-NEXT: Literal@54..55
-- CHECK-NEXT: DecimalLiteral@54..55 1
-- CHECK-NEXT: Semicolon@55..56 ;
-- CHECK-NEXT: Error@61..68
-- CHECK-NEXT: End@61..64 end
-- CHECK-NEXT: If@65..67 if
-- CHECK-NEXT: Semicolon@67..68 ;
-- CHECK-NEXT: WaitStatement@73..78
-- CHECK-NEXT: Wait@73..77 wait
-- CHECK-NEXT: Semicolon@77..78 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:61..64: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
