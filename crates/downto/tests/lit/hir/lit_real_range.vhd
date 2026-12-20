-- A real literal that does not fit a 64-bit float is DT0103.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype real) := 1e308
-- CHECK-NEXT: 1 constant b : (subtype real) := <error>
-- CHECK-NEXT: 2 constant c : (subtype real) := <error>
-- CHECK-NEXT: p.vhd:68..75: error[DT0103]: real literal is out of the supported range
-- CHECK-NEXT: p.vhd:100..111: error[DT0103]: real literal is out of the supported range
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : real := 1.0E308;
  constant b : real := 1.0E400;
  constant c : real := 2#1.0#E2000;
end package;
