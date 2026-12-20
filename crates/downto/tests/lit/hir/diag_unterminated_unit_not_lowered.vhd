-- An unterminated unit is not indexed and so not lowered.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 1
-- CHECK-NEXT: p.vhd:96..96: error[DT0101]: expected 'end' in design unit
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 1;
end package;
package q is
  constant b : integer := 2;
