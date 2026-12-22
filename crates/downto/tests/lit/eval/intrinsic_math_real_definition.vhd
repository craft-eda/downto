-- ROUND, CEIL, FLOOR and TRUNC of MATH_REAL return the integer their
-- declarations define (LRM 16.6 b): ROUND the nearest, a halfway value
-- away from 0.0. The bundled body, a guideline only (G.1.2), departs from
-- the definition for some arguments: it rounds X + 0.5 before taking its
-- floor, so ROUND(0.49999999999999994) would be 1.0 and
-- ROUND(4503599627370497.0), where X + 0.5 is rounded to an even
-- integer, would be 4503599627370498.0; and it returns an argument of
-- magnitude at least REAL(INTEGER'HIGH) unchanged, so
-- ROUND(2147483646.7), whose argument is within the domain every
-- implementation must support, would be 2147483647.2. The intrinsics
-- follow the definition, so --no-intrinsics, which runs the body, gives
-- other values for `a` to `f`, `l` and `m`; the differential test leaves
-- this fixture out for that reason. An alias denotes the function itself
-- (LRM 6.6.1), so a call through `rnd` is answered as a direct call
-- (`m`).
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.r package t.vhd
-- CHECK-NEXT:   constant work.r.a = 0.0
-- CHECK-NEXT:   constant work.r.b = 0.0
-- CHECK-NEXT:   constant work.r.c = 2147483647.0
-- CHECK-NEXT:   constant work.r.d = -2147483647.0
-- CHECK-NEXT:   constant work.r.e = 2147483647.0
-- CHECK-NEXT:   constant work.r.f = -3000000000.0
-- CHECK-NEXT:   constant work.r.g = 2147483646.0
-- CHECK-NEXT:   constant work.r.h = 3.0
-- CHECK-NEXT:   constant work.r.i = -3.0
-- CHECK-NEXT:   constant work.r.j = -1.0
-- CHECK-NEXT:   constant work.r.k = 0.0
-- CHECK-NEXT:   constant work.r.l = 4503599627370497.0
-- CHECK-NEXT:   constant work.r.m = 0.0
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.math_real.all;
package r is
  constant a : real := round(0.49999999999999994);
  constant b : real := round(-0.49999999999999994);
  constant c : real := round(2147483646.7);
  constant d : real := round(-2147483646.7);
  constant e : real := floor(2147483647.5);
  constant f : real := ceil(-3000000000.25);
  constant g : real := trunc(2147483646.7);
  constant h : real := round(2.5);
  constant i : real := round(-2.5);
  constant j : real := floor(-0.5);
  constant k : real := ceil(-0.5);
  constant l : real := round(4503599627370497.0);
  alias rnd is round[real return real];
  constant m : real := rnd(0.49999999999999994);
end package;
