-- As diag_library_package_instances_of_each_other, by way of three packages: an
-- instance of a holds one of b, that one of c, and that one of a again (LRM
-- 4.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT: t.vhd:605..611: warning[DT0470]: k is not known: ib is declared in an instance of a and leads to another one by way of ic, ia, so the instances have no end (LRM 4.9) (in package @work.i)
-- CHECK-NEXT: t.vhd:322..326: note: reported here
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
package c is
  generic (w : natural);
  constant k : natural;
end package;
package body a is
  package ib is new work.b generic map (w => w + 1);
  constant k : natural := ib.k;
end package body;
package body b is
  package ic is new work.c generic map (w => w + 1);
  constant k : natural := ic.k;
end package body;
package body c is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
package i is new work.a generic map (w => 1);
entity top is
end entity;
architecture t of top is
  constant c : natural := work.i.k;
begin
end architecture;
