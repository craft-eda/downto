-- Ranges keep both bounds and the direction; attribute ranges stay names.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 subtype a is (subtype integer (range (to 0 7)))
-- CHECK-NEXT: 1 subtype b is (subtype integer (range (downto 7 0)))
-- CHECK-NEXT: 2 subtype c is (subtype integer (range v'range))
-- CHECK-NEXT: 3 subtype d is (subtype integer (range v'reverse_range))
-- CHECK-NEXT: 4 type e array ((to 0 3), b) of (subtype bit)
-- CHECK-NEXT: 5 implicit e
-- CHECK-NEXT: 6 type f array (natural range <>, integer range <>) of (subtype bit)
-- CHECK-NEXT: 7 implicit f
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  subtype a is integer range 0 to 7;
  subtype b is integer range 7 downto 0;
  subtype c is integer range v'range;
  subtype d is integer range v'reverse_range;
  type e is array (0 to 3, b) of bit;
  type f is array (natural range <>, integer range <>) of bit;
end package;
