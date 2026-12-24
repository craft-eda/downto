-- The generic map of a nested package's header is resolved in the
-- package, just after its generic list (LRM 4.7, 12.2): the package's own
-- generics are in scope there, so m => a names the generic a, as in the
-- header of a library package. NVC 1.23.1 rejects the design; GHDL 6.1.0
-- accepts it.
-- RUN: downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: 75..76 a -> formal work.p.n.a@generic
-- CHECK-NEXT: 83..84 m -> formal work.p.n.m@generic
-- CHECK-NEXT: 88..89 a -> work.p.n.a@generic
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  package n is
    generic (a, m : integer);
    generic map (a => 1, m => a);
    constant c : integer := m;
  end package n;
end package;
