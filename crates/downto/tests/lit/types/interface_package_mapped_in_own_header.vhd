-- The type of an interface package that the header of its own package maps to
-- i1 is the type of i1 (LRM 4.7, 6.5.5): x <= y is legal.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: signal work.top(a).x : work.i1.t
-- CHECK-NEXT: signal work.top(a).y : work.m.s (base work.i1.t)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
end package;
package i1 is new work.gp generic map (k => 1);
package m is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i1);
  subtype s is ip.t;
  constant v : integer := ip.n;
end package;
entity top is end entity;
architecture a of top is
  constant c : integer := work.m.v;
  signal x : work.i1.t;
  signal y : work.m.s;
begin
  x <= y;
end architecture;
