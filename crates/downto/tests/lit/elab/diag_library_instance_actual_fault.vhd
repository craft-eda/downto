-- An actual of a package instance declared in a library package that reads a
-- deferred constant is evaluated when the package is elaborated (LRM 4.8,
-- 14.2, 14.4.2.9), and a fault in it is reported there, whether or not
-- anything reads the instance: x = 10, so 5 - x is no natural.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant v : natural = 20
-- CHECK-NEXT: t.vhd:439..451: error[DT0400]: value -5 is outside the range 0 to 2147483647 of natural (in package @work.c)
-- CHECK-NEXT: t.vhd:530..542: error[DT0400]: value -5 is outside the range 0 to 2147483647 of natural (in package @work.c)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package d is
  constant x : natural;
end package;
package a is
  constant x : natural;
end package;
package body a is
  constant x : natural := work.d.x + 1;
end package body;
package body d is
  constant x : natural := 9;
end package body;
package g is
  generic (w : natural);
  constant k : natural := w * 2;
end package;
package c is
  package gi is new work.g generic map (w => work.a.x);
  package gh is new work.g generic map (w => 5 - work.a.x);
end package;
package body c is
  package gb is new work.g generic map (w => 5 - work.a.x);
end package body;
entity top is
end entity;
architecture a of top is
  constant v : natural := work.c.gi.k;
begin
end architecture;
