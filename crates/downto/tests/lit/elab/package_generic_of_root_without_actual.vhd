-- The generic package of the root has no actual, so nothing made of it has a
-- value, on any level of a design entity that instantiates itself: the name of
-- the generic package p, and of q in it, means another package on each level
-- (LRM 6.5.5, 14.3.3.5). In rr of e1, the q of p is the q of the root, and not
-- its own, q2. In e2 the package passed on is made of a package of p itself.
-- RUN: downto elab --top work.e1 t.vhd 2>&1 | FileCheck %s
-- CHECK: e1: work.e1(a)
-- CHECK-NEXT:   generic p : ?
-- CHECK-NEXT:   generic q : ?
-- CHECK-NEXT:   generic d : natural = 2
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   gg: if generate, alternative 1
-- CHECK-NEXT:     rr: work.e1(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       generic d : natural = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       gg: if generate, alternative 1
-- CHECK-NEXT:         rr: work.e1(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           generic q : ?
-- CHECK-NEXT:           generic d : natural = 0
-- CHECK-NEXT:           constant c : natural = 12
-- CHECK-NEXT:           gg: if generate, no block
-- CHECK-NEXT:           u: if generate, no block
-- CHECK-NEXT:       u: if generate, no block
-- CHECK-NEXT:   u: if generate, alternative 1
-- CHECK-NEXT:     unknown: work.e2(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : natural = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       gg: if generate, alternative 1
-- CHECK-NEXT:         rr: work.e2(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           generic d : natural = 0
-- CHECK-NEXT:           constant c : ?
-- CHECK-NEXT:           gg: if generate, no block
-- CHECK-NEXT:     known: work.e2(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : natural = 1
-- CHECK-NEXT:       constant c : natural = 7
-- CHECK-NEXT:       gg: if generate, alternative 1
-- CHECK-NEXT:         rr: work.e2(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           generic d : natural = 0
-- CHECK-NEXT:           constant c : natural = 7
-- CHECK-NEXT:           gg: if generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package k is
  generic (w : natural);
end package;
package g is
  generic (package q is new work.k generic map (<>));
end package;
entity e2 is
  generic (package p is new work.g generic map (<>); d : natural := 1);
end entity;
architecture a of e2 is
  constant c : natural := p.q.w;
  package hh is new work.g generic map (q => p.q);
begin
  gg : if d > 0 generate
    rr : entity work.e2 generic map (p => hh, d => d - 1);
  end generate;
end architecture;
entity e1 is
  generic (package p is new work.g generic map (<>);
           package q is new work.k generic map (<>); d : natural := 2);
end entity;
architecture a of e1 is
  constant c : natural := p.q.w;
  package hh is new work.g generic map (q => q);
  package q2 is new work.k generic map (w => d + 10);
  package k2 is new work.k generic map (w => 7);
  package g2 is new work.g generic map (q => k2);
begin
  gg : if d > 0 generate
    rr : entity work.e1 generic map (p => hh, q => q2, d => d - 1);
  end generate;
  u : if d = 2 generate
    unknown : entity work.e2 generic map (p => p);
    known : entity work.e2 generic map (p => g2);
  end generate;
end architecture;
