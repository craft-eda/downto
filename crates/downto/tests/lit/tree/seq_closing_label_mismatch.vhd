architecture a of e is
begin
  process begin
    l1: loop
      wait;
    end loop l2;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..86
-- CHECK-NEXT: LoopStatement@49..86
-- CHECK-NEXT: Label@49..52
-- CHECK-NEXT: DefiningName@49..51
-- CHECK-NEXT: Identifier@49..51 l1
-- CHECK-NEXT: Colon@51..52 :
-- CHECK-NEXT: Loop@53..57 loop
-- CHECK-NEXT: SequentialStatements@64..69
-- CHECK-NEXT: WaitStatement@64..69
-- CHECK-NEXT: Wait@64..68 wait
-- CHECK-NEXT: Semicolon@68..69 ;
-- CHECK-NEXT: End@74..77 end
-- CHECK-NEXT: Loop@78..82 loop
-- CHECK-NEXT: ClosingName@83..85
-- CHECK-NEXT: Identifier@83..85 l2
-- CHECK-NEXT: Semicolon@85..86 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:83..85: error[DT0102]: closing label differs from the statement label
-- CHECK-NOT: error[
