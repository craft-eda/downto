architecture a of e is
begin
  process begin
    if a = b
      x := 1;
    end if;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..93
-- CHECK-NEXT: IfStatement@49..83
-- CHECK-NEXT: IfBranch@49..71
-- CHECK-NEXT: If@49..51 if
-- CHECK-NEXT: BinaryExpr@52..57
-- CHECK-NEXT: SimpleName@52..53
-- CHECK-NEXT: Identifier@52..53 a
-- CHECK-NEXT: Equal@54..55 =
-- CHECK-NEXT: SimpleName@56..57
-- CHECK-NEXT: Identifier@56..57 b
-- CHECK-NEXT: Then@57..57 missing
-- CHECK-NEXT: SequentialStatements@64..71
-- CHECK-NEXT: SimpleVariableAssignment@64..71
-- CHECK-NEXT: SimpleName@64..65
-- CHECK-NEXT: Identifier@64..65 x
-- CHECK-NEXT: Assign@66..68 :=
-- CHECK-NEXT: Literal@69..70
-- CHECK-NEXT: DecimalLiteral@69..70 1
-- CHECK-NEXT: Semicolon@70..71 ;
-- CHECK-NEXT: End@76..79 end
-- CHECK-NEXT: If@80..82 if
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: WaitStatement@88..93
-- CHECK-NEXT: Wait@88..92 wait
-- CHECK-NEXT: Semicolon@92..93 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:57..57: error[DT0101]: expected 'then'
-- CHECK-NOT: error[
