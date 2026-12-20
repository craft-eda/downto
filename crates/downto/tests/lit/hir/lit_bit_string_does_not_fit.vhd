-- Dropping a significant character is DT0020.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype bit_vector) := <error>
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := <error>
-- CHECK-NEXT: 2 constant c : (subtype bit_vector) := <error>
-- CHECK-NEXT: p.vhd:42..49: error[DT0020]: bit string value needs 9 characters and does not fit length 8
-- CHECK-NEXT: p.vhd:80..87: error[DT0020]: bit string value needs 8 characters and does not fit length 4
-- CHECK-NEXT: p.vhd:118..125: error[DT0020]: bit string value needs 8 characters and does not fit length 6
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : bit_vector := 8D"300";
  constant b : bit_vector := 4UX"1F";
  constant c : bit_vector := 6SX"B8";
end package;
