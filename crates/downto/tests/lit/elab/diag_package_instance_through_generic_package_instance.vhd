-- As package_instance_of_package_with_generic_package, but t declares an
-- instance of h: now an instance of t holds one of b, which holds one of t again
-- (LRM 4.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT: t.vhd:599..605: warning[DT0470]: j is not known: it is declared in an instance of b and leads to another one by way of hh, q, so the instances have no end (LRM 4.9) (in instance :top)
-- CHECK-NEXT: t.vhd:474..478: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package b is
  generic (w : natural);
  constant k : natural;
end package;
package t is
  generic (w : natural);
  constant j : natural := w + 100;
  package h is
    generic (v : natural);
    package q is new work.b generic map (w => v);
    constant z : natural := q.k;
  end package;
  package hh is new h generic map (v => w);
  constant l : natural := hh.z;
end package;
package body b is
  package it is new work.t generic map (w => w + 1);
  constant k : natural := it.j;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture x of top is
  package bb is new work.b generic map (w => n);
  constant c : natural := bb.k;
begin
end architecture;
