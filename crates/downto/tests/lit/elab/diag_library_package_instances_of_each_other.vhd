-- The bodies of a and b each declare an instance of the other, so the text an
-- instance of a stands for has no end (LRM 4.9). The packages are accepted, and
-- elaboration ends: ib, the instance that leads back to a, has no values, which
-- the read of ib.k reports with the way back. i.j, which needs no instance of
-- the other package, has its value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   constant d : natural = 2
-- CHECK-NEXT: t.vhd:475..481: warning[DT0470]: k is not known: ib is declared in an instance of a and leads to another one by way of ia, so the instances have no end (LRM 4.9) (in package @work.i)
-- CHECK-NEXT: t.vhd:313..317: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package a is
  generic (w : natural);
  constant j : natural := w + 1;
  constant k : natural;
end package;
package b is
  generic (w : natural);
  constant j : natural := w + 1;
  constant k : natural;
end package;
package body a is
  package ib is new work.b generic map (w => w + 1);
  constant k : natural := ib.k;
end package body;
package body b is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
package i is new work.a generic map (w => 1);
entity top is
end entity;
architecture t of top is
  constant c : natural := work.i.k;
  constant d : natural := work.i.j;
begin
end architecture;
