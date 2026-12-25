-- A generic package nested in another is read through an alias of its
-- instance, through a use clause, from the body of the package around it, and
-- through an interface package that denotes the instance around it (LRM 4.9,
-- 6.5.5, 6.6, 12.4).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   generic g : natural = 6
-- CHECK-NEXT:   constant c : natural = 11
-- CHECK-NEXT:   constant c2 : natural = 11
-- CHECK-NEXT:   constant c3 : natural = 63
-- CHECK-NEXT:   constant l : natural = 16
-- CHECK-NEXT:   constant l2 : natural = 16
-- CHECK-NEXT:   constant l3 : natural = 78
-- CHECK-NEXT:   s1: work.sub(x)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     constant c : natural = 41
-- CHECK-NEXT:     constant d : natural = 11
-- CHECK-NEXT:     constant e : natural = 145
-- CHECK-NEXT:     constant f : natural = 22
-- CHECK-NEXT:   s2: work.sub(x)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     constant c : natural = 46
-- CHECK-NEXT:     constant d : natural = 16
-- CHECK-NEXT:     constant e : natural = 170
-- CHECK-NEXT:     constant f : natural = 32
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package a is
  generic (n : natural);
  package h is
    generic (m : natural);
    constant v : natural := m + n;
    function two return natural;
  end package;
  package i is new h generic map (m => 10);
  alias ai is i;
  use i.all;
  constant k : natural := v;
  constant k2 : natural := ai.v;
  constant k3 : natural := two;
  function fk return natural;
end package;
package body a is
  package body h is
    function two return natural is begin return 2 * v; end function;
  end package body;
  package j is new h generic map (m => 20);
  constant kj : natural := j.v;
  function fk return natural is
  begin
    return kj + j.two;
  end function;
end package body;
package lib is new work.a generic map (n => 1);
entity sub is
  generic (package p is new work.a generic map (<>));
end entity;
architecture x of sub is
  package q is new p.h generic map (m => 40);
  constant c : natural := q.v;
  constant d : natural := p.i.v;
  constant e : natural := q.two + p.fk;
  constant f : natural := p.k3;
begin
end architecture;
entity top is generic (g : natural := 6); end entity;
architecture x of top is
  package loc is new work.a generic map (n => g);
  constant c : natural := work.lib.k;
  constant c2 : natural := work.lib.k2;
  constant c3 : natural := work.lib.fk;
  constant l : natural := loc.k;
  constant l2 : natural := loc.k2;
  constant l3 : natural := loc.fk;
begin
  s1 : entity work.sub generic map (p => work.lib);
  s2 : entity work.sub generic map (p => loc);
end architecture;
