-- Other graphic characters stand for themselves, replicated to the digit width.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype std_logic_vector) := b"1111----"
-- CHECK-NEXT: 1 constant b : (subtype std_logic_vector) := b"ZZZ001"
-- CHECK-NEXT: 2 constant c : (subtype std_logic_vector) := b"0X1"
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : std_logic_vector := X"F-";
  constant b : std_logic_vector := O"Z1";
  constant c : std_logic_vector := B"0X1";
end package;
