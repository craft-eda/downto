-- A design entity instantiates itself with mm, made of an instance declared in
-- its own generic package p. The actual p.inn.r is known by static evaluation
-- alone, as p is bound with values elaboration gives and p.inn is not, so it is
-- passed as what it denotes, work.lg, and not by a name that means a part of mm
-- at the next level. Every value is known: c = 7 + 1, and o = 8, from p.r.inn of
-- mid, then 9 (LRM 6.5.5, 14.3.3.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   u: work.mid(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     u: work.e(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : natural = 2
-- CHECK-NEXT:       constant c : natural = 8
-- CHECK-NEXT:       constant o : natural = 8
-- CHECK-NEXT:       gn: if generate, alternative 1
-- CHECK-NEXT:         u: work.e(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           generic d : natural = 1
-- CHECK-NEXT:           constant c : natural = 8
-- CHECK-NEXT:           constant o : natural = 9
-- CHECK-NEXT:           gn: if generate, alternative 1
-- CHECK-NEXT:             u: work.e(a)
-- CHECK-NEXT:               generic p : ?
-- CHECK-NEXT:               generic d : natural = 0
-- CHECK-NEXT:               constant c : natural = 8
-- CHECK-NEXT:               constant o : natural = 9
-- CHECK-NEXT:               gn: if generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package k is
  generic (w : natural);
  constant v : natural := w + 1;
end package;
package g is
  generic (package q is new work.k generic map (<>));
  package inn is new work.k generic map (w => q.v);
end package;
package h is
  generic (package r is new work.g generic map (<>));
  constant s : natural := r.q.v;
end package;
package m is
  generic (package s is new work.h generic map (<>); package o is new work.k generic map (<>));
  package inn is new work.h generic map (r => s.r);
end package;
package lk is new work.k generic map (w => 7);
package lg is new work.g generic map (q => work.lk);
entity e is
  generic (package p is new work.m generic map (<>); d : natural);
end entity;
architecture a of e is
  constant c : natural := p.inn.s;
  constant o : natural := p.o.w;
  package k9 is new work.k generic map (w => 9);
  package mm is new work.m generic map (s => p.inn, o => k9);
begin
  gn : if d > 0 generate
    u : entity work.e generic map (p => mm, d => d - 1);
  end generate;
end architecture;
entity mid is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of mid is
  package h1 is new work.h generic map (r => work.lg);
  package m1 is new work.m generic map (s => h1, o => p.r.inn);
begin
  u : entity work.e generic map (p => m1, d => 2);
end architecture;
entity top is end entity;
architecture a of top is
  package h1 is new work.h generic map (r => work.lg);
begin
  u : entity work.mid generic map (p => h1);
end architecture;
