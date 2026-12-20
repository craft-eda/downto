-- Real literals in any base denote exact values rounded once to the nearest
-- double, ties to even; a based literal in base 10 equals the decimal one.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype real) := 0.3
-- CHECK-NEXT: 1 constant b : (subtype real) := 0.3
-- CHECK-NEXT: 2 constant c : (subtype real) := 1.7976931348623157e308
-- CHECK-NEXT: 3 constant d : (subtype real) := 5.06e-321
-- CHECK-NEXT: 4 constant e : (subtype real) := 1.0000000000000002
-- CHECK-NEXT: 5 constant f : (subtype real) := 0.3333333333333333
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : real := 10#0.3#;
  constant b : real := 0.3;
  constant c : real := 10#1.7976931348623157#E308;
  constant d : real := 16#1.0#E-266;
  constant e : real := 2#1.0000000000000000000000000000000000000000000000000001#;
  constant f : real := 3#0.1#;
end package;
