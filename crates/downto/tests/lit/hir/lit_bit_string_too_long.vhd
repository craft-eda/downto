-- A bit string longer than 2**20 characters is DT0021, however large its length.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := <error>
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := <error>
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := b"00000001"
-- CHECK-NEXT: p.vhd:42..53: error[DT0021]: bit string length 1048577 exceeds the implementation limit of 1048576
-- CHECK-NEXT: p.vhd:84..130: error[DT0021]: bit string length exceeds the implementation limit of 1048576
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := 1048577B"1";
  constant b : bit_vector := 999999999999999999999999999999999999999999B"1";
  constant c : bit_vector := 8B"1";
end package;
