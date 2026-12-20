architecture a of e is
begin
  process begin
    loop
      wait;
  end process;
end architecture a;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..100
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..14
-- CHECK-NEXT: Identifier@13..14 a
-- CHECK-NEXT: Of@15..17 of
-- CHECK-NEXT: SimpleName@18..19
-- CHECK-NEXT: Identifier@18..19 e
-- CHECK-NEXT: Is@20..22 is
-- CHECK-NEXT: DeclarativePart@23..23
-- CHECK-NEXT: Begin@23..28 begin
-- CHECK-NEXT: ConcurrentStatements@31..80
-- CHECK-NEXT: ProcessStatement@31..80
-- CHECK-NEXT: Process@31..38 process
-- CHECK-NEXT: DeclarativePart@39..39
-- CHECK-NEXT: Begin@39..44 begin
-- CHECK-NEXT: SequentialStatements@49..65
-- CHECK-NEXT: LoopStatement@49..65
-- CHECK-NEXT: Loop@49..53 loop
-- CHECK-NEXT: SequentialStatements@60..65
-- CHECK-NEXT: WaitStatement@60..65
-- CHECK-NEXT: Wait@60..64 wait
-- CHECK-NEXT: Semicolon@64..65 ;
-- CHECK-NEXT: End@65..65 missing
-- CHECK-NEXT: Loop@65..65 missing
-- CHECK-NEXT: Semicolon@65..65 missing
-- CHECK-NEXT: End@68..71 end
-- CHECK-NEXT: Process@72..79 process
-- CHECK-NEXT: Semicolon@79..80 ;
-- CHECK-NEXT: End@81..84 end
-- CHECK-NEXT: Architecture@85..97 architecture
-- CHECK-NEXT: ClosingName@98..99
-- CHECK-NEXT: Identifier@98..99 a
-- CHECK-NEXT: Semicolon@99..100 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:65..65: error[DT0101]: expected 'end loop'
-- CHECK-NOT: error[
