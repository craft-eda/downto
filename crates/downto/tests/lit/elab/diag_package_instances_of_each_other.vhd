-- Instances of packages whose bodies declare instances of each other have no end
-- (LRM 4.9), whether they are declared in an architecture with a static actual
-- (s) or with one that waits for its generic (i), are instances of packages the
-- architecture declares itself (l), or are declared in a subprogram (q). Each
-- read that finds no value for that reason is reported with the way back.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c1 : ?
-- CHECK-NEXT:   constant c2 : ?
-- CHECK-NEXT:   constant c3 : ?
-- CHECK-NEXT:   constant c4 : ?
-- CHECK-NEXT: t.vhd:492..498: warning[DT0470]: k is not known: ib is declared in an instance of a and leads to another one by way of ia, so the instances have no end (LRM 4.9) (in instance :top)
-- CHECK-NEXT: t.vhd:247..251: note: reported here
-- CHECK-NEXT: t.vhd:540..546: warning[DT0470]: k is not known: ib is declared in an instance of a and leads to another one by way of ia, so the instances have no end (LRM 4.9) (in instance :top)
-- CHECK-NEXT: t.vhd:247..251: note: reported here
-- CHECK-NEXT: t.vhd:1008..1010: warning[DT0470]: k is not known: ib is declared in an instance of la and leads to another one by way of ia, so the instances have no end (LRM 4.9) (in instance :top)
-- CHECK-NEXT: t.vhd:837..841: note: reported here
-- CHECK-NEXT: t.vhd:1277..1278: warning[DT0470]: k is not known: ib is declared in an instance of a and leads to another one by way of ia, so the instances have no end (LRM 4.9), in the call of f (in instance :top)
-- CHECK-NEXT: t.vhd:247..251: note: reported here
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
  constant k : natural := ib.k;
end package body;
package body b is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  package s is new work.a generic map (w => 1);
  package i is new work.a generic map (w => n);
  package la is
    generic (w : natural);
    constant k : natural;
  end package;
  package lb is
    generic (w : natural);
    constant k : natural;
  end package;
  package body la is
    package ib is new lb generic map (w => w + 1);
    constant k : natural := ib.k;
  end package body;
  package body lb is
    package ia is new la generic map (w => w + 1);
    constant k : natural := ia.k;
  end package body;
  package l is new la generic map (w => n);
  function f return natural is
    package q is new work.a generic map (w => n);
  begin
    return q.k;
  end function;
  constant c1 : natural := s.k;
  constant c2 : natural := i.k;
  constant c3 : natural := l.k;
  constant c4 : natural := f;
begin
end architecture;
