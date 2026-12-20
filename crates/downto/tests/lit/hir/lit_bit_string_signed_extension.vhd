-- A longer signed bit string repeats its leftmost character; unsigned pads with zeros.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype std_logic_vector) := b"11111111----"
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := b"000000001111"
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b"0001110000"
-- CHECK-NEXT: 3 constant d : (subtype bit_vector) := b"001111"
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : std_logic_vector := 12SX"F-";
  constant b : bit_vector := 12UX"F";
  constant c : bit_vector := 10SX"70";
  constant d : bit_vector := 6X"F";
end package;
