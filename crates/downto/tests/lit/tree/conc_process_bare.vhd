architecture a of e is
begin
  process
  begin
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..71
-- CHECK-NEXT: ProcessStatement@31..71
-- CHECK-NEXT: Process@31..38 process
-- CHECK-NEXT: DeclarativePart@41..41
-- CHECK-NEXT: Begin@41..46 begin
-- CHECK-NEXT: SequentialStatements@51..56
-- CHECK-NEXT: WaitStatement@51..56
-- CHECK-NEXT: Wait@51..55 wait
-- CHECK-NEXT: Semicolon@55..56 ;
-- CHECK-NEXT: End@59..62 end
-- CHECK-NEXT: Process@63..70 process
-- CHECK-NEXT: Semicolon@70..71 ;
