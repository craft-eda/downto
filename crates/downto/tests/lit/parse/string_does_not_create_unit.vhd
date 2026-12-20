entity e is end;
entity f is end; "entity g is end;"
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 0..16 Entity e
-- CHECK-NEXT: 17..33 Entity f
-- CHECK-NOT: Entity g
-- CHECK: input.vhd:34..52: error[DT0100]: expected design unit
