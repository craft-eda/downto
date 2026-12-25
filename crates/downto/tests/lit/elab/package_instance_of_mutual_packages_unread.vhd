-- The bodies of a and b declare instances of each other, so an instance of one
-- has no end (LRM 4.9), but no constant reads the instance declared in the other:
-- the constants have their values and elaboration reports nothing.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : natural = 4
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package a is
  generic (w : natural);
  constant k : natural;
end package;
package b is
  generic (w : natural);
  constant k : natural;
end package;
package body a is
  package ib is new work.b generic map (w => w + 1);
  constant k : natural := w;
end package body;
package body b is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := w;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  package i is new work.a generic map (w => n);
  constant c : natural := i.k;
begin
end architecture;
