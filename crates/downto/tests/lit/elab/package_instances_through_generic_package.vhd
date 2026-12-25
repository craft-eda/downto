-- The body of b declares an instance of a, whose generic package is an instance
-- of b that is declared elsewhere: that is no instance of b inside itself, and
-- every constant has its value (LRM 4.9, 6.5.5). b0.k = 3 + 3 = 6 and i.k =
-- 3 + 4 = 7.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : natural = 6
-- CHECK-NEXT:   constant d : natural = 7
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package b is
  generic (w : natural);
  constant j : natural := w;
  constant k : natural;
end package;
package a is
  generic (v : natural; package p is new work.b generic map (<>));
  constant m : natural;
end package;
package body a is
  constant m : natural := p.j + v;
end package body;
package b0 is new work.b generic map (w => 3);
package body b is
  package ia is new work.a generic map (v => w, p => work.b0);
  constant k : natural := ia.m;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  package i is new work.b generic map (w => n);
  constant c : natural := work.b0.k;
  constant d : natural := i.k;
begin
end architecture;
