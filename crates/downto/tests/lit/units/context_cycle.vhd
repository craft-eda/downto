-- A context reference cycle is reported once, by the first context on it, and not again as a dependency cycle.
-- RUN: not downto units c=ctx.vhd 2>&1 | FileCheck %s
-- CHECK: c.a context
-- CHECK: ctx.vhd:38..39: error[DT0210]: context reference cycle: c.a -> c.b -> c.a
-- CHECK-NOT: error
-- FILE: ctx.vhd
context a is
  library c;
  context c.b;
end context;
context b is
  library c;
  context c.a;
end context;
