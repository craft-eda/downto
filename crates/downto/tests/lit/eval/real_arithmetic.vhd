-- Floating-point arithmetic, "**" with a negative exponent (LRM 9.2.8) and
-- conversion from REAL to INTEGER, which rounds halfway values away from
-- zero (9.3.6 leaves the choice to the implementation). 2.0 ** (-1074) is
-- the least subnormal: no intermediate product overflows. NVC 1.23.1 and
-- GHDL 6.1.0 report the same values, except that GHDL gives 0.0 for
-- pow_tiny.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.add = 1.75
-- CHECK-NEXT:   constant work.p.div = 0.25
-- CHECK-NEXT:   constant work.p.pow_neg = 0.25
-- CHECK-NEXT:   constant work.p.pow_zero = 1.0
-- CHECK-NEXT:   constant work.p.pow_tiny = 5e-324
-- CHECK-NEXT:   constant work.p.neg = -1e300
-- CHECK-NEXT:   constant work.p.to_int = 3
-- CHECK-NEXT:   constant work.p.to_int_neg = -3
-- CHECK-NEXT:   constant work.p.to_int_low = 2
-- CHECK-NEXT:   constant work.p.to_real = 7.0
-- CHECK-NEXT:   constant work.p.hi = 1.7976931348623157e308
-- CHECK-NEXT:   constant work.p.cmp = true
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant add : real := 1.5 + 0.25;
  constant div : real := 1.0 / 4.0;
  constant pow_neg : real := 2.0 ** (-2);
  constant pow_zero : real := 0.0 ** 0;
  constant pow_tiny : real := 2.0 ** (-1074);
  constant neg : real := -(1.0e300);
  constant to_int : integer := integer(2.5);
  constant to_int_neg : integer := integer(-2.5);
  constant to_int_low : integer := integer(2.49);
  constant to_real : real := real(7);
  constant hi : real := real'high;
  constant cmp : boolean := 0.1 + 0.2 > 0.3;
end package;
