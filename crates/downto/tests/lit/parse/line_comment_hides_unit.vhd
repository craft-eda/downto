entity e is end; -- entity hidden is end;
entity f is end;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..16 Entity e
-- CHECK-NEXT: 42..58 Entity f
-- CHECK-NOT: hidden
