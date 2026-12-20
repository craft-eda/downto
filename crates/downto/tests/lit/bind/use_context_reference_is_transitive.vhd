-- A context declaration may reference another one; its clauses apply
-- transitively, including the library clause for util (LRM 13.3, 13.4).
-- RUN: downto bind util=p.vhd ctxs=ctx.vhd e.vhd | FileCheck %s
-- CHECK: ctxs.inner context ctx.vhd
-- CHECK-NEXT: 39..43 util -> util@library
-- CHECK-NEXT: 44..45 p -> util.p@package
-- CHECK-NEXT: ctxs.outer context ctx.vhd
-- CHECK-NEXT: 107..111 ctxs -> ctxs@library
-- CHECK-NEXT: 112..117 inner -> ctxs.inner@context
-- CHECK: work.e entity e.vhd
-- CHECK: 65..66 c -> util.p.c@constant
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
