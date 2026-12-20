-- A unit with syntax errors still lowers; missing parts become missing expressions.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (+ 1 <missing>)
-- CHECK-NEXT: 1 signal s : <missing>
-- CHECK-NEXT: 2 constant b : (subtype integer) := 2
-- CHECK-NEXT: p.vhd:42..42: error[DT0101]: expected an expression
-- CHECK-NEXT: p.vhd:56..56: error[DT0101]: expected a subtype indication
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 1 +;
  signal s : ;
  constant b : integer := 2;
end package;
