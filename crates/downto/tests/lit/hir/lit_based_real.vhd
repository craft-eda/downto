-- Based real literals scale the mantissa by the base raised to the exponent.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype real) := 12.0
-- CHECK-NEXT: 1 constant b : (subtype real) := 15.5
-- CHECK-NEXT: 2 constant c : (subtype real) := 0.25
-- CHECK-NEXT: 3 constant d : (subtype real) := 1.25
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : real := 2#1.1#E3;
  constant b : real := 16#F.8#;
  constant c : real := 2#1.0#E-2;
  constant d : real := 10#1.25#;
end package;
