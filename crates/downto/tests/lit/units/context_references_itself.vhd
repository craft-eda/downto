-- A self-reference is a cycle of length one.
-- RUN: not downto units c=ctx.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0210]: context reference cycle: c.a -> c.a
-- CHECK: error[DT0211]: design unit c.a depends on itself
-- FILE: ctx.vhd
context a is
  library c;
  context c.a;
end context;
