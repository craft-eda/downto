-- Nothing can be selected from a package instance in its own generic map (LRM
-- 4.9, 12.3): a constant, a function, an alias or a package that it holds.
-- Elaboration ends, and what depends on such an actual has no value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT: constant c1 : ?
-- CHECK-NEXT: constant c2 : ?
-- CHECK-NEXT: constant c3 : ?
-- CHECK-NEXT: constant c4 : ?
-- CHECK-NEXT: constant c5 : ?
-- CHECK: error[DT0214]: n is not declared in package instance work.q1
-- CHECK: error[DT0214]: f is not declared in package instance work.q2
-- CHECK: error[DT0214]: pa is not declared in package instance work.q3
-- CHECK: error[DT0214]: held is not declared in package instance work.q4
-- CHECK: error[DT0211]: design unit work.q5 depends on itself
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package gp is
  generic (k : integer);
  constant n : integer := k;
  function f return integer;
end package;
package body gp is
  function f return integer is begin return n; end function;
end package body;
package gq is
  generic (package ip is new work.gp generic map (<>));
  alias pa is ip;
  constant m : integer := ip.n;
  package held is new work.gp generic map (k => pa.n);
end package;
package q1 is new work.gp generic map (k => q1.n);
package q2 is new work.gp generic map (k => q2.f);
package q3 is new work.gq generic map (ip => q3.pa);
package q4 is new work.gq generic map (ip => q4.held);
package q5 is new work.gq generic map (ip => work.q5.held);
entity top is
end entity;
architecture t of top is
  constant c1 : integer := work.q1.n;
  constant c2 : integer := work.q2.f;
  constant c3 : integer := work.q3.m;
  constant c4 : integer := work.q4.held.n;
  constant c5 : integer := work.q5.held.n;
begin
end architecture;
