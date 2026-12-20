-- Hexadecimal bit strings expand each digit to four bits; underscores separate digits.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := b"00011111"
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := b"10101011"
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b""
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := X"1_F";
  constant b : bit_vector := x"aB";
  constant c : bit_vector := X"";
end package;
