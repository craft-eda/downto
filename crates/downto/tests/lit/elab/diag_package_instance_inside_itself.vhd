-- The body of a declares an instance of a, which is an error (LRM 4.9).
-- Elaboration ends all the same and gives that instance no values.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT: t.vhd:118..119: error[DT0218]: package work.a is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:296..302: warning[DT0470]: k is not known: ia is an instance of a declared in an instance of a, so the instances have no end (LRM 4.9) (in instance :top)
-- CHECK-NEXT: t.vhd:172..176: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package a is
  generic (w : natural);
  constant k : natural;
end package;
package body a is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  package i is new work.a generic map (w => n);
  constant c : natural := i.k;
begin
end architecture;
