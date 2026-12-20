architecture a of e is
begin
  c2: postponed tick;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..50
-- CHECK-NEXT: ConcurrentProcedureCall@31..50
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 c2
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: Postponed@35..44 postponed
-- CHECK-NEXT: SimpleName@45..49
-- CHECK-NEXT: Identifier@45..49 tick
-- CHECK-NEXT: Semicolon@49..50 ;
