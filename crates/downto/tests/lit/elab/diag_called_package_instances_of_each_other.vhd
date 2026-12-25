-- A function of an instance calls that of the next, and the instances have no
-- end (LRM 4.9): the call is not followed, and reported.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT: t.vhd:621..624: warning[DT0470]: f is not known: ib is declared in an instance of a and leads to another one by way of ia, so the instances have no end (LRM 4.9), in the call of f (in instance :top)
-- CHECK-NEXT: t.vhd:275..279: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package a is
  generic (w : natural);
  function f return natural;
end package;
package b is
  generic (w : natural);
  function f return natural;
end package;
package body a is
  package ib is new work.b generic map (w => w + 1);
  function f return natural is begin return ib.f; end function;
end package body;
package body b is
  package ia is new work.a generic map (w => w + 1);
  function f return natural is begin return ia.f; end function;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  package i is new work.a generic map (w => n);
  constant c : natural := i.f;
begin
end architecture;
