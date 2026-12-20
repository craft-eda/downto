architecture a of e is
begin
  p: process begin wait; end postponed process p;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ProcessStatement@31..78
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 p
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: Process@34..41 process
-- CHECK-NEXT: DeclarativePart@42..42
-- CHECK-NEXT: Begin@42..47 begin
-- CHECK-NEXT: SequentialStatements@48..53
-- CHECK-NEXT: WaitStatement@48..53
-- CHECK-NEXT: Wait@48..52 wait
-- CHECK-NEXT: Semicolon@52..53 ;
-- CHECK-NEXT: End@54..57 end
-- CHECK-NEXT: Error@58..67
-- CHECK-NEXT: Postponed@58..67 postponed
-- CHECK-NEXT: Process@68..75 process
-- CHECK-NEXT: ClosingName@76..77
-- CHECK-NEXT: Identifier@76..77 p
-- CHECK-NEXT: Semicolon@77..78 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:58..67: error[DT0101]: only a postponed process ends with 'end postponed process'
-- CHECK-NOT: error[
