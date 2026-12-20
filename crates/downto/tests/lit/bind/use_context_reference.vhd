-- A context reference has the effect of the library and use clauses of the
-- named context declaration written in its place (LRM 13.3, 13.4).
-- RUN: downto bind util=p.vhd ctxs=ctx.vhd e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 22..26 ctxs -> ctxs@library
-- CHECK-NEXT: 27..32 outer -> ctxs.outer@context
-- CHECK-NEXT: 58..61 bit -> std.standard.bit@type
-- CHECK-NEXT: 65..66 c -> util.p.c@constant
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK: 126..130 util -> util@library
-- CHECK-NEXT: 131..132 p -> util.p@package
-- CHECK-NEXT: 133..134 c -> util.p.c@constant
-- CHECK-NOT: unresolved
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
  library ctxs;
  context ctxs.inner;
end context;
-- FILE: e.vhd
library ctxs;
context ctxs.outer;
entity e is
  port (x : bit := c);
end entity;
architecture a of e is
  constant k : bit := util.p.c;
begin
end architecture;
