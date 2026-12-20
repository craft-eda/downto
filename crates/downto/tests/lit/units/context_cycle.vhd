-- Each context on a reference cycle reports it once; the dependency cycle is reported too.
-- RUN: not downto units c=ctx.vhd 2>&1 | FileCheck %s
-- CHECK: c.a context
-- CHECK: ctx.vhd:38..39: error[DT0210]: context reference cycle: c.a -> c.b -> c.a
-- CHECK: ctx.vhd:38..39: error[DT0211]: circular dependency: c.a -> c.b -> c.a
-- CHECK: ctx.vhd:92..93: error[DT0210]: context reference cycle: c.b -> c.a -> c.b
-- FILE: ctx.vhd
context a is
  library c;
  context c.b;
end context;
context b is
  library c;
  context c.a;
end context;
