architecture a of e is
begin
  block begin end block;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..53
-- CHECK-NEXT: BlockStatement@31..53
-- CHECK-NEXT: Block@31..36 block
-- CHECK-NEXT: DeclarativePart@37..37
-- CHECK-NEXT: Begin@37..42 begin
-- CHECK-NEXT: ConcurrentStatements@43..43
-- CHECK-NEXT: End@43..46 end
-- CHECK-NEXT: Block@47..52 block
-- CHECK-NEXT: Semicolon@52..53 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..36: error[DT0101]: this statement requires a label
-- CHECK-NOT: error[
