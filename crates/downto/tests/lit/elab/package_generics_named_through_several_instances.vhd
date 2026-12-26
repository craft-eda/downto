-- A package named through the generic packages of several instances, as p.r.q
-- where p denotes h1 and r the actual g1 of h1, is the actual q has in the
-- actual of r (LRM 6.5.5, 8.3, 14.3.3.5). It has the values of k1 wherever it
-- is passed: to a design entity (u1, u2), in an instance made of it (u3), to a
-- component (u4), in a binding indication (u5) and to a block (u6), from one
-- level further down (deep), and by a design entity that instantiates itself
-- until a generate condition ends it (rec).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   m: work.mid(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     u1: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 2
-- CHECK-NEXT:     u2: work.leafg(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 2
-- CHECK-NEXT:       constant d : natural = 3
-- CHECK-NEXT:     u3: work.leafg(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 2
-- CHECK-NEXT:       constant d : natural = 3
-- CHECK-NEXT:     u4: work.leaf(a) [component leaf]
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 2
-- CHECK-NEXT:     u5: work.leaf(a) [component socket]
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 2
-- CHECK-NEXT:     u6: block
-- CHECK-NEXT:       generic b : ?
-- CHECK-NEXT:       constant c : natural = 3
-- CHECK-NEXT:   n: work.deep(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     u1: work.mid(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       u1: work.leaf(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         constant c : natural = 2
-- CHECK-NEXT:       u2: work.leafg(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         constant c : natural = 2
-- CHECK-NEXT:         constant d : natural = 3
-- CHECK-NEXT:       u3: work.leafg(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         constant c : natural = 2
-- CHECK-NEXT:         constant d : natural = 3
-- CHECK-NEXT:       u4: work.leaf(a) [component leaf]
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         constant c : natural = 2
-- CHECK-NEXT:       u5: work.leaf(a) [component socket]
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         constant c : natural = 2
-- CHECK-NEXT:       u6: block
-- CHECK-NEXT:         generic b : ?
-- CHECK-NEXT:         constant c : natural = 3
-- CHECK-NEXT:     u2: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 2
-- CHECK-NEXT:   r: work.rec(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : natural = 2
-- CHECK-NEXT:     constant c : natural = 2
-- CHECK-NEXT:     gn: if generate, alternative 1
-- CHECK-NEXT:       u: work.rec(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic d : natural = 1
-- CHECK-NEXT:         constant c : natural = 2
-- CHECK-NEXT:         gn: if generate, alternative 1
-- CHECK-NEXT:           u: work.rec(a)
-- CHECK-NEXT:             generic p : ?
-- CHECK-NEXT:             generic d : natural = 0
-- CHECK-NEXT:             constant c : natural = 2
-- CHECK-NEXT:             gn: if generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package k is
  generic (w : natural);
  constant v : natural := w + 1;
end package;
package g is
  generic (package q is new work.k generic map (<>));
  constant s : natural := q.v;
end package;
package h is
  generic (package r is new work.g generic map (<>));
end package;
package j is
  generic (package s is new work.h generic map (<>));
end package;
entity leaf is
  generic (package p is new work.k generic map (<>));
end entity;
architecture a of leaf is
  constant c : natural := p.w;
begin
end architecture;
entity leafg is
  generic (package p is new work.g generic map (<>));
end entity;
architecture a of leafg is
  constant c : natural := p.q.w;
  constant d : natural := p.s;
begin
end architecture;
-- Down to depth 0, each level names the package through a longer instance.
entity rec is
  generic (package p is new work.h generic map (<>); d : natural);
end entity;
architecture a of rec is
  constant c : natural := p.r.q.w;
  package gg is new work.g generic map (q => p.r.q);
  package hh is new work.h generic map (r => gg);
begin
  gn : if d > 0 generate
    u : entity work.rec generic map (p => hh, d => d - 1);
  end generate;
end architecture;
entity mid is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of mid is
  component leaf is
    generic (package p is new work.k generic map (<>));
  end component;
  component socket is end component;
  for u5 : socket use entity work.leaf generic map (p => p.r.q);
  package gg is new work.g generic map (q => p.r.q);
begin
  u1 : entity work.leaf generic map (p => p.r.q);
  u2 : entity work.leafg generic map (p => p.r);
  u3 : entity work.leafg generic map (p => gg);
  u4 : component leaf generic map (p => p.r.q);
  u5 : component socket;
  u6 : block is
    generic (package b is new work.k generic map (<>));
    generic map (b => p.r.q);
    constant c : natural := b.v;
  begin
  end block;
end architecture;
entity deep is
  generic (package p is new work.j generic map (<>));
end entity;
architecture a of deep is
begin
  u1 : entity work.mid generic map (p => p.s);
  u2 : entity work.leaf generic map (p => p.s.r.q);
end architecture;
entity top is end entity;
architecture a of top is
  package k1 is new work.k generic map (w => 2);
  package g1 is new work.g generic map (q => k1);
  package h1 is new work.h generic map (r => g1);
  package j1 is new work.j generic map (s => h1);
begin
  m : entity work.mid generic map (p => h1);
  n : entity work.deep generic map (p => j1);
  r : entity work.rec generic map (p => h1, d => 2);
end architecture;
