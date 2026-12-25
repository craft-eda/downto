-- A name may select a generic package of the package a generic package
-- denotes (LRM 8.3, 12.3), and denotes the package associated with it there
-- (6.5.5), through any number of them: with w = 4, q.p.k = 8 through the
-- library instances, and with w = n = 3 it is 6 through those of the
-- architecture. So has a subtype, a function, a component and a generic map
-- that names it.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant a2 : natural = 16
-- CHECK-NEXT:   constant a3 : natural = 16
-- CHECK-NEXT:   constant a4 : natural = 24
-- CHECK-NEXT:   constant a5 : natural = 8
-- CHECK-NEXT:   constant a6 : natural = 8
-- CHECK-NEXT:   signal a7 : st
-- CHECK-NEXT:   constant b2 : natural = 12
-- CHECK-NEXT:   constant b3 : natural = 12
-- CHECK-NEXT:   constant b4 : natural = 18
-- CHECK-NEXT:   constant b5 : natural = 6
-- CHECK-NEXT:   constant b6 : natural = 6
-- CHECK-NEXT:   signal b7 : st
-- CHECK-NEXT:   constant b8 : natural = 12
-- CHECK-NEXT:   s1: work.sub(a)
-- CHECK-NEXT:     generic r : ?
-- CHECK-NEXT:     signal s : sv
-- CHECK-NEXT:     constant c : natural = 12
-- CHECK-NEXT:     u1: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port x : in bit_vector(6 downto 1)
-- CHECK-NEXT:     u2: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port x : in bit_vector(6 downto 1)
-- CHECK-NEXT:   s2: work.sub(a)
-- CHECK-NEXT:     generic r : ?
-- CHECK-NEXT:     signal s : sv
-- CHECK-NEXT:     constant c : natural = 16
-- CHECK-NEXT:     u1: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port x : in bit_vector(8 downto 1)
-- CHECK-NEXT:     u2: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port x : in bit_vector(8 downto 1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural := w * 2;
  type rec is record a : bit_vector(k downto 1); end record;
  subtype sv is bit_vector(k downto 1);
  component leaf is port (x : in sv); end component;
  constant r : rec := (a => (others => '1'));
  function f(x : sv) return natural;
end package;
package body g is
  function f(x : sv) return natural is begin return x'length + k; end function;
end package body;
package g2 is
  generic (package p is new work.g generic map (<>));
  constant c : natural := p.k;
  package inn is new work.g generic map (w => p.k);
end package;
package g3 is
  generic (package q is new work.g2 generic map (<>));
  constant c2 : natural := q.p.f(q.p.r.a);
  subtype st is q.p.sv;
  constant c3 : natural := q.inn.k;
  package z is new work.g2 generic map (p => q.p);
  constant c4 : natural := z.c + z.inn.k;
  component leaf is port (x : in q.p.sv); end component;
end package;
package g4 is
  generic (package r is new work.g3 generic map (<>));
  constant c : natural := r.q.p.k;
  constant d : natural := r.z.p.k;
end package;
package i1 is new work.g generic map (w => 4);
package i2 is new work.g2 generic map (p => work.i1);
package i3 is new work.g3 generic map (q => work.i2);
package i4 is new work.g4 generic map (r => work.i3);
entity leaf is port (x : in bit_vector); end entity;
architecture a of leaf is begin end architecture;
entity sub is generic (package r is new work.g3 generic map (<>)); end entity;
architecture a of sub is
  signal s : r.q.p.sv;
  constant c : natural := r.q.p.k + r.z.p.k;
begin
  u1 : r.q.p.leaf port map (x => s);
  u2 : r.leaf port map (x => s);
end architecture;
entity top is generic (n : natural := 3); end entity;
architecture a of top is
  package l1 is new work.g generic map (w => n);
  package l2 is new work.g2 generic map (p => l1);
  package l3 is new work.g3 generic map (q => l2);
  package l4 is new work.g4 generic map (r => l3);
  constant a2 : natural := work.i3.c2;
  constant a3 : natural := work.i3.c3;
  constant a4 : natural := work.i3.c4;
  constant a5 : natural := work.i4.c;
  constant a6 : natural := work.i4.d;
  signal   a7 : work.i3.st;
  constant b2 : natural := l3.c2;
  constant b3 : natural := l3.c3;
  constant b4 : natural := l3.c4;
  constant b5 : natural := l4.c;
  constant b6 : natural := l4.d;
  signal   b7 : l3.st;
  constant b8 : natural := l4.r.q.p.f(l4.r.z.p.r.a);
begin
  s1 : entity work.sub generic map (r => l3);
  s2 : entity work.sub generic map (r => work.i3);
end architecture;
