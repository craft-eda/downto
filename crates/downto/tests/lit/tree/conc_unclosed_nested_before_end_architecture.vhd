architecture a of e is
begin
  g: if c generate
    p: process begin
      if x then
        loop
          wait;
end architecture a;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..133
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..14
-- CHECK-NEXT: Identifier@13..14 a
-- CHECK-NEXT: Of@15..17 of
-- CHECK-NEXT: SimpleName@18..19
-- CHECK-NEXT: Identifier@18..19 e
-- CHECK-NEXT: Is@20..22 is
-- CHECK-NEXT: DeclarativePart@23..23
-- CHECK-NEXT: Begin@23..28 begin
-- CHECK-NEXT: ConcurrentStatements@31..113
-- CHECK-NEXT: IfGenerate@31..113
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: IfGenerateBranch@34..113
-- CHECK-NEXT: If@34..36 if
-- CHECK-NEXT: SimpleName@37..38
-- CHECK-NEXT: Identifier@37..38 c
-- CHECK-NEXT: Generate@39..47 generate
-- CHECK-NEXT: GenerateStatementBody@52..113
-- CHECK-NEXT: ConcurrentStatements@52..113
-- CHECK-NEXT: ProcessStatement@52..113
-- CHECK-NEXT: Label@52..54
-- CHECK-NEXT: DefiningName@52..53
-- CHECK-NEXT: Identifier@52..53 p
-- CHECK-NEXT: Colon@53..54 :
-- CHECK-NEXT: Process@55..62 process
-- CHECK-NEXT: DeclarativePart@63..63
-- CHECK-NEXT: Begin@63..68 begin
-- CHECK-NEXT: SequentialStatements@75..113
-- CHECK-NEXT: IfStatement@75..113
-- CHECK-NEXT: IfBranch@75..113
-- CHECK-NEXT: If@75..77 if
-- CHECK-NEXT: SimpleName@78..79
-- CHECK-NEXT: Identifier@78..79 x
-- CHECK-NEXT: Then@80..84 then
-- CHECK-NEXT: SequentialStatements@93..113
-- CHECK-NEXT: LoopStatement@93..113
-- CHECK-NEXT: Loop@93..97 loop
-- CHECK-NEXT: SequentialStatements@108..113
-- CHECK-NEXT: WaitStatement@108..113
-- CHECK-NEXT: Wait@108..112 wait
-- CHECK-NEXT: Semicolon@112..113 ;
-- CHECK-NEXT: End@113..113 missing
-- CHECK-NEXT: Loop@113..113 missing
-- CHECK-NEXT: Semicolon@113..113 missing
-- CHECK-NEXT: End@113..113 missing
-- CHECK-NEXT: If@113..113 missing
-- CHECK-NEXT: Semicolon@113..113 missing
-- CHECK-NEXT: End@113..113 missing
-- CHECK-NEXT: Process@113..113 missing
-- CHECK-NEXT: Semicolon@113..113 missing
-- CHECK-NEXT: End@113..113 missing
-- CHECK-NEXT: Generate@113..113 missing
-- CHECK-NEXT: Semicolon@113..113 missing
-- CHECK-NEXT: End@114..117 end
-- CHECK-NEXT: Architecture@118..130 architecture
-- CHECK-NEXT: ClosingName@131..132
-- CHECK-NEXT: Identifier@131..132 a
-- CHECK-NEXT: Semicolon@132..133 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:113..113: error[DT0101]: expected 'end loop'
-- CHECK-NOT: error[
