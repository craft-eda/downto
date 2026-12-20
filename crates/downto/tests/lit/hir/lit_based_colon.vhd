-- Colons may replace the sharp signs of a based literal.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 255
-- CHECK-NEXT: 1 constant b : (subtype real) := 0.5
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 16:FF:;
  constant b : real := 2:0.1:;
end package;
