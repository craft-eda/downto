entity cpu is end entity alu;
entity next_one is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: EntityDeclaration@0..29
-- CHECK-NEXT: Entity@0..6 entity
-- CHECK-NEXT: DefiningName@7..10
-- CHECK: Is@11..13 is
-- CHECK-NEXT: DeclarativePart@14..14
-- CHECK-NEXT: End@14..17 end
-- CHECK-NEXT: Entity@18..24 entity
-- CHECK-NEXT: ClosingName@25..28
-- CHECK: Semicolon@28..29 ;
-- CHECK: EntityDeclaration@30..53
-- CHECK: input.vhd:25..28: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: error[
