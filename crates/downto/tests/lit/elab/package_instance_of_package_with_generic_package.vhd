-- The generic package h, declared in t, declares an instance of b, whose body
-- declares an instance of t. Nothing instantiates h: elaborating it only makes
-- its name available (LRM 14.4.2.9), so an instance of t holds no instance and
-- c = 4 + 1 + 100 = 105, without a diagnostic for the declarations of h.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : natural = 105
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
