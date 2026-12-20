-- Decimal integer and real literals, with underscores and exponents.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 1000
-- CHECK-NEXT: 1 constant b : (subtype integer) := 1000
-- CHECK-NEXT: 2 constant c : (subtype integer) := 200
-- CHECK-NEXT: 3 constant d : (subtype real) := 1.5
-- CHECK-NEXT: 4 constant e : (subtype real) := 0.001
-- CHECK-NEXT: 5 constant f : (subtype real) := 3.1415
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 1_000;
  constant b : integer := 1E3;
  constant c : integer := 2e+2;
  constant d : real := 1.5;
  constant e : real := 1.0E-3;
  constant f : real := 3.141_5;
end package;
