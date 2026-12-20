-- Octal digits expand to three bits; binary digits stay.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := b"001111"
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := b"10101010"
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b"0"
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := O"17";
  constant b : bit_vector := B"1010_1010";
  constant c : bit_vector := b"0";
end package;
