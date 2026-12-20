architecture a of e is
begin
  p1: process begin wait; end process p2;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ProcessStatement@31..70
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 p1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: Process@35..42 process
-- CHECK-NEXT: DeclarativePart@43..43
-- CHECK-NEXT: Begin@43..48 begin
-- CHECK-NEXT: SequentialStatements@49..54
-- CHECK-NEXT: WaitStatement@49..54
-- CHECK-NEXT: Wait@49..53 wait
-- CHECK-NEXT: Semicolon@53..54 ;
-- CHECK-NEXT: End@55..58 end
-- CHECK-NEXT: Process@59..66 process
-- CHECK-NEXT: ClosingName@67..69
-- CHECK-NEXT: Identifier@67..69 p2
-- CHECK-NEXT: Semicolon@69..70 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:67..69: error[DT0102]: closing label differs from the statement label
-- CHECK-NOT: error[
