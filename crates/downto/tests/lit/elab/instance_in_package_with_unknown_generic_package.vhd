-- An instance declared in a package has the values its own actuals give it
-- where that package is passed on, also when another generic package of it has
-- no known actual (g1, whose o is the generic package of the root) or one that
-- waits for a generic of the block (g2) (LRM 4.9, 6.5.5, 14.3.3.5).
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
-- CHECK-NEXT:     gn: if generate, alternative 1
-- CHECK-NEXT:       u: work.e(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic d : natural = 0
-- CHECK-NEXT:         constant c : natural = 10
-- CHECK-NEXT:         constant s : natural = 9
-- CHECK-NEXT:         constant w : natural = 9
-- CHECK-NEXT:         constant x : natural = 15
-- CHECK-NEXT:         constant o : ?
-- CHECK-NEXT:         gn: if generate, no block
-- CHECK-NEXT:   u2: work.e(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : natural = 0
-- CHECK-NEXT:     constant c : natural = 10
-- CHECK-NEXT:     constant s : natural = 9
-- CHECK-NEXT:     constant w : natural = 9
-- CHECK-NEXT:     constant x : natural = 15
-- CHECK-NEXT:     constant o : natural = 4
-- CHECK-NEXT:     gn: if generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package k is
  generic (w : natural);
  constant v : natural := w + 1;
end package;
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
