architecture a of e is
begin
  p: process begin
    wait;
end architecture a;
entity next_one is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..77
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..14
-- CHECK-NEXT: Identifier@13..14 a
-- CHECK-NEXT: Of@15..17 of
-- CHECK-NEXT: SimpleName@18..19
-- CHECK-NEXT: Identifier@18..19 e
-- CHECK-NEXT: Is@20..22 is
-- CHECK-NEXT: DeclarativePart@23..23
-- CHECK-NEXT: Begin@23..28 begin
-- CHECK-NEXT: ConcurrentStatements@31..57
-- CHECK-NEXT: ProcessStatement@31..57
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 p
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: Process@34..41 process
-- CHECK-NEXT: DeclarativePart@42..42
-- CHECK-NEXT: Begin@42..47 begin
-- CHECK-NEXT: SequentialStatements@52..57
-- CHECK-NEXT: WaitStatement@52..57
-- CHECK-NEXT: Wait@52..56 wait
-- CHECK-NEXT: Semicolon@56..57 ;
-- CHECK-NEXT: End@57..57 missing
-- CHECK-NEXT: Process@57..57 missing
-- CHECK-NEXT: Semicolon@57..57 missing
-- CHECK-NEXT: End@58..61 end
-- CHECK-NEXT: Architecture@62..74 architecture
-- CHECK-NEXT: ClosingName@75..76
-- CHECK-NEXT: Identifier@75..76 a
-- CHECK-NEXT: Semicolon@76..77 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:57..57: error[DT0101]: expected 'end process'
-- CHECK-NOT: error[
