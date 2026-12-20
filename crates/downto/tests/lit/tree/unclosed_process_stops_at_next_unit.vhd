architecture rtl of e is
begin
  process begin
    wait;
entity next_one is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..56
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..16
-- CHECK-NEXT: Identifier@13..16 rtl
-- CHECK-NEXT: Of@17..19 of
-- CHECK-NEXT: SimpleName@20..21
-- CHECK-NEXT: Identifier@20..21 e
-- CHECK-NEXT: Is@22..24 is
-- CHECK-NEXT: DeclarativePart@25..25
-- CHECK-NEXT: Begin@25..30 begin
-- CHECK-NEXT: ConcurrentStatements@33..56
-- CHECK-NEXT: ProcessStatement@33..56
-- CHECK-NEXT: Process@33..40 process
-- CHECK-NEXT: DeclarativePart@41..41
-- CHECK-NEXT: Begin@41..46 begin
-- CHECK-NEXT: SequentialStatements@51..56
-- CHECK-NEXT: WaitStatement@51..56
-- CHECK-NEXT: Wait@51..55 wait
-- CHECK-NEXT: Semicolon@55..56 ;
-- CHECK-NEXT: End@56..56 missing
-- CHECK-NEXT: Process@56..56 missing
-- CHECK-NEXT: Semicolon@56..56 missing
-- CHECK-NEXT: End@56..56 missing
-- CHECK-NEXT: Semicolon@56..56 missing
-- CHECK-NOT: error[
-- CHECK: input.vhd:56..56: error[DT0101]: expected 'end process'
-- CHECK-NOT: error[
