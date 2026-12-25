-- Packages whose bodies instantiate each other through aliases lead back to
-- themselves (LRM 4.9, 6.6.1): with --strict each instantiation on the cycle
-- is an error, and elaboration ends and gives what it reads no value, in a
-- library instance and in one of the architecture.
-- RUN: not downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT: constant c : ?
-- CHECK-NEXT: constant d : ?
-- CHECK: error[DT0916]: package work.b is instantiated inside package work.a, and its instances hold instances of package work.a in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK: error[DT0916]: package work.a is instantiated inside package work.b, and its instances hold instances of package work.b in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK: warning[DT0470]: k is not known: ib is declared in an instance of a and leads to another one by way of ia, so the instances have no end (LRM 4.9) (in package @work.lib)
-- CHECK: warning[DT0470]: k is not known: ia is declared in an instance of b and leads to another one by way of ib, so the instances have no end (LRM 4.9) (in instance :top)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package a is
  generic (n : integer);
  constant k : integer;
end package;
package b is
  generic (n : integer);
  constant k : integer;
end package;
package names is
  alias aa is work.a;
  alias bb is work.b;
end package;
package body a is
  package ib is new work.names.bb generic map (n => n + 1);
  constant k : integer := ib.k;
end package body;
package body b is
  package ia is new work.names.aa generic map (n => n + 1);
  constant k : integer := ia.k;
end package body;
package lib is new work.names.aa generic map (n => 1);
entity top is
end entity;
architecture t of top is
  constant c : integer := work.lib.k;
  package l is new work.names.bb generic map (n => 2);
  constant d : integer := l.k;
begin
end architecture;
