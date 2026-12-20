-- LRM 15.8 extends a signed bit string with its leftmost character. An empty
-- value has none, so a signed empty bit string with a nonzero length is DT0020.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := <error>
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := b""
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b"000"
-- CHECK-NEXT: 3 constant d : (subtype bit_vector) := b""
-- CHECK-NEXT: p.vhd:42..47: error[DT0020]: signed bit string has no leftmost character to extend to length 7
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := 7SB"";
  constant b : bit_vector := 0SB"";
  constant c : bit_vector := 3UB"";
  constant d : bit_vector := SX"";
end package;
