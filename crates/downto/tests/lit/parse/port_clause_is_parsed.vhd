entity e is port (a : in bit); end;
entity f is end;
-- RUN: downto parse %s 2>&1 | FileCheck %s
-- CHECK: 0..35 Entity e
-- CHECK-NEXT: 36..52 Entity f
-- CHECK-NOT: error
