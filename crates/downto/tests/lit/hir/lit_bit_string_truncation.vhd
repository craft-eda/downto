-- A shorter length drops leftmost zeros, or for signed strings copies of the new sign.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := b"001111"
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := b"111000"
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b"111"
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := 6UX"0F";
  constant b : bit_vector := 6SX"F8";
  constant c : bit_vector := 3UO"07";
end package;
