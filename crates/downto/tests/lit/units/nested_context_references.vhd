-- Libraries of nested context references are visible through the outer context.
-- RUN: downto units c=ctx.vhd e.vhd | FileCheck %s
-- CHECK: c.inner context
-- CHECK-NEXT: c.outer context
-- CHECK-NEXT: deps c.inner
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps c.outer
-- CHECK: order c.inner
-- CHECK-NEXT: order c.outer
-- CHECK-NEXT: order work.e
-- FILE: ctx.vhd
context inner is
  library deep;
end context;
context outer is
  library c;
  context c.inner;
end context;
-- FILE: e.vhd
library c;
context c.outer;
use deep.all;
entity e is
end;
