-- A unit that references a cyclic context gets no diagnostic of its own.
-- RUN: not downto units c=ctx.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: work.u entity
-- CHECK-NEXT: deps c.a
-- CHECK: error[DT0210]: context reference cycle: c.a -> c.b -> c.a
-- CHECK: error[DT0210]: context reference cycle: c.b -> c.a -> c.b
-- CHECK-NOT: u.vhd:
-- FILE: ctx.vhd
context a is
  library c;
  context c.b;
end context;
context b is
  library c;
  context c.a;
end context;
-- FILE: u.vhd
library c;
context c.a;
entity u is
end;
