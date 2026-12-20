entity \Cpu\ is end \cpu\;
entity ok is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: EntityDeclaration@0..26
-- CHECK-NEXT: Entity@0..6 entity
-- CHECK-NEXT: DefiningName@7..12
-- CHECK: Is@13..15 is
-- CHECK-NEXT: DeclarativePart@16..16
-- CHECK-NEXT: End@16..19 end
-- CHECK-NEXT: ClosingName@20..25
-- CHECK: Semicolon@25..26 ;
-- CHECK: EntityDeclaration@27..44
-- CHECK: input.vhd:20..25: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: error[
