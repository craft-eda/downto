-- Units with identical text lower identically wherever they appear; only diagnostics carry positions.
-- RUN: not downto hir a.vhd b.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package a.vhd
-- CHECK-NEXT: 0 constant c : (subtype integer) := (aggregate (=> others 0) (=> 1 2))
-- CHECK-NEXT: work.q package b.vhd
-- CHECK-NEXT: 0 constant c : (subtype integer) := (aggregate (=> others 0) (=> 1 2))
-- CHECK-NEXT: a.vhd:40..46: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NEXT: b.vhd:49..55: error[DT0112]: 'others' must be the only choice of the last element association
-- FILE: a.vhd
package p is
  constant c : integer := (others => 0, 1 => 2);
end;
-- FILE: b.vhd
-- moved
package q is
  constant c : integer := (others => 0, 1 => 2);
end;
