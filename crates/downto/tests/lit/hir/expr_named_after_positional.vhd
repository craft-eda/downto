-- Positional associations after named ones are DT0111.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (apply f 1 (=> y 2))
-- CHECK-NEXT: 1 constant b : (subtype integer) := (apply f (=> x 1) 2)
-- CHECK-NEXT: 2 constant c : (subtype integer_vector) := (aggregate (=> 0 1) 2)
-- CHECK-NEXT: p.vhd:89..90: error[DT0111]: positional association after a named association
-- CHECK-NEXT: p.vhd:135..136: error[DT0111]: positional association after a named association
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := f(1, y => 2);
  constant b : integer := f(x => 1, 2);
  constant c : integer_vector := (0 => 1, 2);
end package;
