-- A design entity that instantiates itself with an instance of g made of a
-- package of its own generic package p, as the generic p, is correct. The
-- generic package of the root has no actual, so no level has a value, and p.q
-- of one level is not taken for that of the next (LRM 6.5.5, 14.3.3.5).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK: e: work.e(a)
-- CHECK-NEXT:   generic p : ?
-- CHECK-NEXT:   generic d : natural = 2
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   gg: if generate, alternative 1
-- CHECK-NEXT:     rr: work.e(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : natural = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       gg: if generate, alternative 1
-- CHECK-NEXT:         rr: work.e(a)
-- CHECK-NEXT:           generic p : ?
-- CHECK-NEXT:           generic d : natural = 0
-- CHECK-NEXT:           constant c : ?
-- CHECK-NEXT:           gg: if generate, no block
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package k is
  generic (w : natural);
end package;
package g is
  generic (package q is new work.k generic map (<>));
end package;
entity e is
  generic (package p is new work.g generic map (<>); d : natural := 2);
end entity;
architecture a of e is
  constant c : natural := p.q.w;
  package hh is new work.g generic map (q => p.q);
begin
  gg : if d > 0 generate
    rr : entity work.e generic map (p => hh, d => d - 1);
  end generate;
end architecture;
