-- A generic package declared in a generic package reads a generic, a type and
-- a constant of the package around it. Each instance has those of the instance
-- around it (LRM 4.9): an instance written in the package itself (a), one
-- written outside through an instance of a design entity (ih) or with a static
-- actual (ih4). i has w = 4 and i4 has w = 3.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : natural = 5
-- CHECK-NEXT:   constant c4 : natural = 4
-- CHECK-NEXT:   constant d : natural = 5
-- CHECK-NEXT:   constant d4 : natural = 4
-- CHECK-NEXT:   constant e : natural = 9
-- CHECK-NEXT:   constant e4 : natural = 12
-- CHECK-NEXT:   constant f : e = q
-- CHECK-NEXT:   constant f4 : e = q
-- CHECK-NEXT:   constant l : natural = 5
-- CHECK-NEXT:   signal s : arr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package t is
  generic (w : natural);
  type e is (p, q);
  package h is
    generic (v : natural);
    constant z : natural := v + w;
    constant g : e := q;
    type arr is array (0 to w) of e;
  end package;
  package a is new h generic map (v => 1);
  constant j : natural := a.z;
  constant ja : a.arr := (others => p);
end package;
entity top is
  generic (n : natural := 4);
end entity;
architecture x of top is
  package i is new work.t generic map (w => n);
  package i4 is new work.t generic map (w => 3);
  package ih is new i.h generic map (v => n + 1);
  package ih4 is new i4.h generic map (v => 9);
  constant c : natural := i.j;
  constant c4 : natural := i4.j;
  constant d : natural := i.a.z;
  constant d4 : natural := i4.a.z;
  constant e : natural := ih.z;
  constant e4 : natural := ih4.z;
  constant f : i.e := i.a.g;
  constant f4 : i4.e := ih4.g;
  constant l : natural := i.ja'length;
  signal s : ih.arr;
begin
end architecture;
