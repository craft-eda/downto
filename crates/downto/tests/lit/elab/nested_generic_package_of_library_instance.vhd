-- A generic package declared in a package that is instantiated as a library
-- unit reads a generic of that package. The instance declared in it is read
-- from outside, as is an instance made of the nested package through the
-- library instance (LRM 4.9): 10 + 1 and 100 + 1.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : integer = 11
-- CHECK-NEXT:   constant d : integer = 101
-- CHECK-NEXT:   constant e : integer = 11
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package a is
  generic (n : integer);
  package h is
    generic (m : integer);
    constant v : integer := m + n;
  end package;
  package i is new h generic map (m => 10);
  constant k : integer := i.v;
end package;
package lib is new work.a generic map (n => 1);
package l2 is new work.lib.h generic map (m => 100);
entity top is end entity;
architecture t of top is
  constant c : integer := work.lib.k;
  constant d : integer := work.l2.v;
  constant e : integer := work.lib.i.v;
begin
end architecture;
