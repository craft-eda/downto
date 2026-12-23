-- Inside a package, an expanded name whose prefix is the package's simple
-- name selects the package's own declarations visible at that place (LRM
-- 12.3), also the literals an alias of a type declares with it (LRM 6.6.3).
-- NVC 1.23.1 accepts this; GHDL 6.1.0 rejects the last selection as an
-- ambiguity between the literal and the alias of that literal.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: p -> work.p@package
-- CHECK-NEXT: n -> work.p.n@type
-- CHECK: g -> work.p.g@alias
-- CHECK-NEXT: s -> work.p.s@literal
-- CHECK: p -> work.p@package
-- CHECK-NEXT: r -> work.p.r@literal
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type n is (r, s);
  alias g is p.n;
  constant c : g := s;
  constant d : n := p.r;
end package;
