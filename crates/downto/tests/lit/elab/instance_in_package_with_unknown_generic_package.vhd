-- An instance declared in a package has the values its own actuals give it
-- where that package is passed on, also when another generic package of it has
-- no known actual (g1, whose o is the generic package of the root) or one that
-- waits for a generic of the block (g2). It keeps them, and its functions run,
-- where it is passed on itself (v1, v2) (LRM 4.9, 6.5.5, 14.3.3.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic r : ?
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   u1: work.e(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : natural = 1
-- CHECK-NEXT:     constant c : natural = 10
-- CHECK-NEXT:     constant s : natural = 9
-- CHECK-NEXT:     constant w : natural = 9
-- CHECK-NEXT:     constant x : natural = 15
-- CHECK-NEXT:     constant o : ?
-- CHECK-NEXT:     v1: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 10
-- CHECK-NEXT:       constant f : natural = 10
-- CHECK-NEXT:     v2: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 15
-- CHECK-NEXT:       constant f : natural = 15
-- CHECK-NEXT:     gn: if generate, alternative 1
-- CHECK-NEXT:       u: work.e(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic d : natural = 0
-- CHECK-NEXT:         constant c : natural = 10
-- CHECK-NEXT:         constant s : natural = 9
-- CHECK-NEXT:         constant w : natural = 9
-- CHECK-NEXT:         constant x : natural = 15
-- CHECK-NEXT:         constant o : ?
-- CHECK-NEXT:         v1: work.leaf(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           constant c : natural = 10
-- CHECK-NEXT:           constant f : natural = 10
-- CHECK-NEXT:         v2: work.leaf(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           constant c : natural = 15
-- CHECK-NEXT:           constant f : natural = 15
-- CHECK-NEXT:         gn: if generate, no block
-- CHECK-NEXT:   u2: work.e(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : natural = 0
-- CHECK-NEXT:     constant c : natural = 10
-- CHECK-NEXT:     constant s : natural = 9
-- CHECK-NEXT:     constant w : natural = 9
-- CHECK-NEXT:     constant x : natural = 15
-- CHECK-NEXT:     constant o : natural = 4
-- CHECK-NEXT:     v1: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 10
-- CHECK-NEXT:       constant f : natural = 10
-- CHECK-NEXT:     v2: work.leaf(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       constant c : natural = 15
-- CHECK-NEXT:       constant f : natural = 15
-- CHECK-NEXT:     gn: if generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package k is
  generic (w : natural);
  constant v : natural := w + 1;
  function f(x : natural) return natural;
end package;
package body k is
  function f(x : natural) return natural is
  begin
    return x + w;
  end function;
end package body;
package m is
  generic (w : natural);
  package kk is new work.k generic map (w => w + 5);
end package;
package g is
  generic (package q is new work.k generic map (<>); package o is new work.k generic map (<>));
  constant s : natural := q.w;
  package inn is new work.k generic map (w => q.w);
  package ino is new work.k generic map (w => o.w);
  package im is new work.m generic map (w => q.w);
end package;
entity leaf is
  generic (package p is new work.k generic map (<>));
end entity;
architecture a of leaf is
  constant c : natural := p.v;
  constant f : natural := p.f(1);
begin
end architecture;
entity e is
  generic (package p is new work.g generic map (<>); d : natural);
end entity;
architecture a of e is
  constant c : natural := p.inn.v;
  constant s : natural := p.s;
  constant w : natural := p.inn.w;
  constant x : natural := p.im.kk.v;
  constant o : natural := p.ino.v;
begin
  v1 : entity work.leaf generic map (p => p.inn);
  v2 : entity work.leaf generic map (p => p.im.kk);
  gn : if d > 0 generate
    u : entity work.e generic map (p => p, d => d - 1);
  end generate;
end architecture;
entity top is
  generic (package r is new work.k generic map (<>); n : natural := 3);
end entity;
architecture a of top is
  package k1 is new work.k generic map (w => 9);
  package kn is new work.k generic map (w => n);
  package g1 is new work.g generic map (q => k1, o => r);
  package g2 is new work.g generic map (q => k1, o => kn);
begin
  u1 : entity work.e generic map (p => g1, d => 1);
  u2 : entity work.e generic map (p => g2, d => 0);
end architecture;
