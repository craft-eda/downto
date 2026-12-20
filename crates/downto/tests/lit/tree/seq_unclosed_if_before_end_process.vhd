architecture a of e is
begin
  process begin
    if a then
      x := 1;
  end process;
end architecture a;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..107
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..14
-- CHECK-NEXT: Identifier@13..14 a
-- CHECK-NEXT: Of@15..17 of
-- CHECK-NEXT: SimpleName@18..19
-- CHECK-NEXT: Identifier@18..19 e
-- CHECK-NEXT: Is@20..22 is
-- CHECK-NEXT: DeclarativePart@23..23
-- CHECK-NEXT: Begin@23..28 begin
-- CHECK-NEXT: ConcurrentStatements@31..87
-- CHECK-NEXT: ProcessStatement@31..87
-- CHECK-NEXT: Process@31..38 process
-- CHECK-NEXT: DeclarativePart@39..39
-- CHECK-NEXT: Begin@39..44 begin
-- CHECK-NEXT: SequentialStatements@49..72
-- CHECK-NEXT: IfStatement@49..72
-- CHECK-NEXT: IfBranch@49..72
-- CHECK-NEXT: If@49..51 if
-- CHECK-NEXT: SimpleName@52..53
-- CHECK-NEXT: Identifier@52..53 a
-- CHECK-NEXT: Then@54..58 then
-- CHECK-NEXT: SequentialStatements@65..72
-- CHECK-NEXT: SimpleVariableAssignment@65..72
-- CHECK-NEXT: SimpleName@65..66
-- CHECK-NEXT: Identifier@65..66 x
-- CHECK-NEXT: Assign@67..69 :=
-- CHECK-NEXT: Literal@70..71
-- CHECK-NEXT: DecimalLiteral@70..71 1
-- CHECK-NEXT: Semicolon@71..72 ;
-- CHECK-NEXT: End@72..72 missing
-- CHECK-NEXT: If@72..72 missing
-- CHECK-NEXT: Semicolon@72..72 missing
-- CHECK-NEXT: End@75..78 end
-- CHECK-NEXT: Process@79..86 process
-- CHECK-NEXT: Semicolon@86..87 ;
-- CHECK-NEXT: End@88..91 end
-- CHECK-NEXT: Architecture@92..104 architecture
-- CHECK-NEXT: ClosingName@105..106
-- CHECK-NEXT: Identifier@105..106 a
-- CHECK-NEXT: Semicolon@106..107 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:72..72: error[DT0101]: expected 'end if'
-- CHECK-NOT: error[
