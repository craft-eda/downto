-- A context reference inside a context declaration may not have the
-- prefix WORK (LRM 13.4).
-- RUN: not downto bind util=p.vhd ctx.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.outer context ctx.vhd
-- CHECK-NEXT: 91..95 work -> unresolved
-- CHECK-NEXT: 96..101 inner -> unresolved
-- CHECK: ctx.vhd:91..95: error[DT0212]: a context declaration cannot refer to library WORK
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant c : bit := '1';
end package;
-- FILE: ctx.vhd
context inner is
  library util;
  use util.p.all;
end context;
context outer is
  context work.inner;
end context;
-- FILE: e.vhd
context work.outer;
entity e is
  port (x : bit := c);
end entity;
