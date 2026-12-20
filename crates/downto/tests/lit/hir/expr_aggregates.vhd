-- Aggregates keep positional and named elements with their choices.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer_vector) := (aggregate 1 2 3)
-- CHECK-NEXT: 1 constant b : (subtype integer_vector) := (aggregate (=> (to 0 3) 1) (=> others 0))
-- CHECK-NEXT: 2 constant c : (subtype integer_vector) := (aggregate (=> (| 1 2) 5) (=> others 0))
-- CHECK-NEXT: 3 constant d : (subtype bit_vector) := (aggregate (=> others '0'))
-- CHECK-NEXT: 4 constant e : (subtype matrix) := (aggregate (aggregate 1 2) (aggregate 3 4))
-- CHECK-NEXT: 5 constant f : (subtype rec) := (aggregate (=> x 1) (=> y '0'))
-- CHECK-NEXT: 6 constant g : (subtype integer_vector) := (aggregate (=> 1 7))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer_vector := (1, 2, 3);
  constant b : integer_vector := (0 to 3 => 1, others => 0);
  constant c : integer_vector := (1 | 2 => 5, others => 0);
  constant d : bit_vector := (others => '0');
  constant e : matrix := ((1, 2), (3, 4));
  constant f : rec := (x => 1, y => '0');
  constant g : integer_vector := (1 => 7);
end package;
