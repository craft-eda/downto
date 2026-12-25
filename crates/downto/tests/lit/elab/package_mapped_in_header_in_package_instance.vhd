-- A package that maps its own generics is elaborated where it is declared (LRM
-- 4.7), so one declared in a generic package has values in each instance of
-- that package.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c1 : integer = 5
-- CHECK-NEXT:   constant c2 : integer = 5
-- CHECK-NEXT:   constant c3 : integer = 5
-- CHECK-NEXT:   constant c4 : integer = 5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (k : integer);
  constant n : integer := k;
end package;
package o is
  generic (w : integer);
  package li is new work.gp generic map (k => w);
  package m is
    generic (package ip is new work.gp generic map (<>));
    generic map (ip => li);
    constant v : integer := ip.n;
    constant u : integer := w;
    constant u2 : integer := li.n;
  end package;
  constant v2 : integer := m.v;
end package;
package oi is new work.o generic map (w => 5);
entity top is end entity;
architecture a of top is
  constant c1 : integer := work.oi.m.v;
  constant c2 : integer := work.oi.m.u;
  constant c3 : integer := work.oi.m.u2;
  constant c4 : integer := work.oi.v2;
begin
end architecture;
