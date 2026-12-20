-- 'others' must be the only choice of the last element; otherwise DT0112.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer_vector) := (aggregate (=> others 0) (=> 1 2))
-- CHECK-NEXT: 1 constant b : (subtype integer_vector) := (aggregate (=> (| 1 others) 0))
-- CHECK-NEXT: 2 constant c : (subtype integer_vector) := (aggregate (=> others 1) (=> others 2))
-- CHECK-NEXT: p.vhd:47..53: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NEXT: p.vhd:107..113: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NEXT: p.vhd:155..161: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer_vector := (others => 0, 1 => 2);
  constant b : integer_vector := (1 | others => 0);
  constant c : integer_vector := (others => 1, others => 2);
end package;
