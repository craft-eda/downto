package p is
  function f return bit is begin return '0'; end;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SubprogramBody@15..62
-- CHECK-NEXT: SubprogramSpecification@15..36
-- CHECK: Is@37..39 is
-- CHECK-NEXT: DeclarativePart@40..40
-- CHECK-NEXT: Begin@40..45 begin
-- CHECK-NEXT: SequentialStatements@46..57
-- CHECK: End@58..61 end
-- CHECK-NEXT: Semicolon@61..62 ;
-- CHECK: input.vhd:15..23: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK-NOT: error[
