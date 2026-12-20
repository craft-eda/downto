package body p is
  function f return bit is begin return '0'; end function g;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SubprogramBody@20..78
-- CHECK-NEXT: SubprogramSpecification@20..41
-- CHECK: Is@42..44 is
-- CHECK-NEXT: DeclarativePart@45..45
-- CHECK-NEXT: Begin@45..50 begin
-- CHECK-NEXT: SequentialStatements@51..62
-- CHECK: End@63..66 end
-- CHECK-NEXT: Function@67..75 function
-- CHECK-NEXT: ClosingName@76..77
-- CHECK: Semicolon@77..78 ;
-- CHECK: input.vhd:76..77: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: error[
