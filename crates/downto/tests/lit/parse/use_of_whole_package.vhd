use a.p;
entity e is end;
-- RUN: downto parse %s 2>&1 | FileCheck %s
-- CHECK: 9..25 Entity e
-- CHECK-NOT: error
