architecture a of e is
begin
  process begin
    loop
      else
      wait;
    end loop;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..90
-- CHECK-NEXT: LoopStatement@49..90
-- CHECK-NEXT: Loop@49..53 loop
-- CHECK-NEXT: SequentialStatements@60..76
-- CHECK-NEXT: Error@60..64
-- CHECK-NEXT: Else@60..64 else
-- CHECK-NEXT: WaitStatement@71..76
-- CHECK-NEXT: Wait@71..75 wait
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NEXT: End@81..84 end
-- CHECK-NEXT: Loop@85..89 loop
-- CHECK-NEXT: Semicolon@89..90 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:60..64: error[DT0101]: expected a sequential statement
-- CHECK-NOT: error[
