-- The actual of an interface package is an instance of the package that the
-- formal names, each as the instances around it have that package (LRM 4.9,
-- 6.5.7.2): in a package instantiation, a design entity, a component and a
-- block.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   constant r : integer = 6
-- CHECK-NEXT:   e: work.sub(x)
-- CHECK-NEXT:     generic a : ?
-- CHECK-NEXT:     generic b : ?
-- CHECK-NEXT:     constant c : integer = 8
-- CHECK-NEXT:   c: work.sub(x) [component sub]
-- CHECK-NEXT:     generic a : ?
-- CHECK-NEXT:     generic b : ?
-- CHECK-NEXT:     constant c : integer = 6
-- CHECK-NEXT:   k: block
-- CHECK-NEXT:     generic a : ?
-- CHECK-NEXT:     generic b : ?
-- CHECK-NEXT:     constant c : integer = 8
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  generic (g : integer);
  package h is
    generic (k : integer);
    constant c : integer := k + g;
  end package;
  package n is
    generic (m : integer);
    package q is
      generic (package ip is new h generic map (<>));
      constant c : integer := ip.c;
    end package;
    package i is new h generic map (k => m);
  end package;
  package ni is new n generic map (m => 5);
  package i is new h generic map (k => 7);
end package;
package pi is new work.p generic map (g => 1);
package qi is new work.pi.ni.q generic map (ip => work.pi.ni.i);
entity sub is
  generic (package a is new work.p generic map (<>); package b is new a.h generic map (<>));
end entity;
architecture x of sub is
  constant c : integer := b.c;
begin
end architecture;
entity top is end entity;
architecture x of top is
  component sub is
    generic (package a is new work.p generic map (<>); package b is new a.h generic map (<>));
  end component;
  constant r : integer := work.qi.c;
begin
  e : entity work.sub generic map (a => work.pi, b => work.pi.i);
  c : component sub generic map (a => work.pi, b => work.pi.ni.i);
  k : block is
    generic (package a is new work.p generic map (<>); package b is new a.h generic map (<>));
    generic map (a => work.pi, b => work.pi.i);
    constant c : integer := b.c;
  begin
  end block;
end architecture;
