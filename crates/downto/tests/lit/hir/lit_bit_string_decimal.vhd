-- Decimal bit strings convert to binary without leading zeros.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := b"11111111"
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := b"000011111111"
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b"0"
-- CHECK-NEXT: 3 constant d : (subtype bit_vector) := b"10000000000"
-- CHECK-NEXT: 4 constant e : (subtype bit_vector) := b"100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := D"255";
  constant b : bit_vector := 12D"255";
  constant c : bit_vector := D"0";
  constant d : bit_vector := D"1_024";
  constant e : bit_vector := D"340282366920938463463374607431768211456";
end package;
