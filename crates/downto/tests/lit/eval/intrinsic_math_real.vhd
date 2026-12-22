-- MATH_REAL is specified by the mathematical definition of each function
-- and its declaration (LRM 16.6 b); its body is a guideline (G.1.2). The
-- precision required is that of the floating types, binary64 (16.6 d,
-- 5.2.5.1), and the results each declaration prescribes for special
-- arguments take precedence (16.6 e): every one of them is delivered here,
-- by intrinsics for SIGN, CEIL, FLOOR, ROUND, TRUNC, "MOD", REALMAX and
-- REALMIN and by the interpreted body for the rest, whose operations are
-- those of binary64 and so the same on every platform. An argument outside
-- a function's domain is reported by an assertion of severity ERROR
-- (16.6 f), a warning (DT0412), and the call returns what the body
-- returns. "MOD" has the sign of its divisor. "MOD"(-5.0e-324, 1.0) is 1.0,
-- the binary64 value nearest the exact result, though the declaration
-- gives the range ABS(MOD(X, Y)) < ABS(Y); the text does not say which
-- of the two governs (16.6 b, d, e), and the body's value is kept. With
-- --no-intrinsics the bodies give the same output.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.m package t.vhd
-- CHECK-NEXT:   constant work.m.floor0 = 0.0
-- CHECK-NEXT:   constant work.m.round0 = 0.0
-- CHECK-NEXT:   constant work.m.trunc0 = 0.0
-- CHECK-NEXT:   constant work.m.max_eq = 2.0
-- CHECK-NEXT:   constant work.m.min_eq = -3.0
-- CHECK-NEXT:   constant work.m.sqrt0 = 0.0
-- CHECK-NEXT:   constant work.m.sqrt1 = 1.0
-- CHECK-NEXT:   constant work.m.cbrt0 = 0.0
-- CHECK-NEXT:   constant work.m.cbrt1 = 1.0
-- CHECK-NEXT:   constant work.m.cbrtm1 = -1.0
-- CHECK-NEXT:   constant work.m.ipow0 = 1.0
-- CHECK-NEXT:   constant work.m.ipowz = 0.0
-- CHECK-NEXT:   constant work.m.ipow1 = 7.0
-- CHECK-NEXT:   constant work.m.ipow1y = 1.0
-- CHECK-NEXT:   constant work.m.rpow0 = 1.0
-- CHECK-NEXT:   constant work.m.rpowz = 0.0
-- CHECK-NEXT:   constant work.m.rpow1 = 7.25
-- CHECK-NEXT:   constant work.m.rpow1y = 1.0
-- CHECK-NEXT:   constant work.m.exp0 = 1.0
-- CHECK-NEXT:   constant work.m.exp1 = true
-- CHECK-NEXT:   constant work.m.expm1 = true
-- CHECK-NEXT:   constant work.m.expbig = 0.0
-- CHECK-NEXT:   constant work.m.log1 = 0.0
-- CHECK-NEXT:   constant work.m.loge = 1.0
-- CHECK-NEXT:   constant work.m.log2_1 = 0.0
-- CHECK-NEXT:   constant work.m.log2_2 = 1.0
-- CHECK-NEXT:   constant work.m.log10_1 = 0.0
-- CHECK-NEXT:   constant work.m.log10_10 = 1.0
-- CHECK-NEXT:   constant work.m.logb1 = 0.0
-- CHECK-NEXT:   constant work.m.logbb = 1.0
-- CHECK-NEXT:   constant work.m.sin_pi = 0.0
-- CHECK-NEXT:   constant work.m.sin_0 = 0.0
-- CHECK-NEXT:   constant work.m.sin_half = 1.0
-- CHECK-NEXT:   constant work.m.sin_3half = -1.0
-- CHECK-NEXT:   constant work.m.cos_half = 0.0
-- CHECK-NEXT:   constant work.m.cos_0 = 1.0
-- CHECK-NEXT:   constant work.m.cos_pi = -1.0
-- CHECK-NEXT:   constant work.m.tan_pi = 0.0
-- CHECK-NEXT:   constant work.m.asin0 = 0.0
-- CHECK-NEXT:   constant work.m.asin1 = true
-- CHECK-NEXT:   constant work.m.asinm1 = true
-- CHECK-NEXT:   constant work.m.acos1 = 0.0
-- CHECK-NEXT:   constant work.m.acos0 = true
-- CHECK-NEXT:   constant work.m.acosm1 = true
-- CHECK-NEXT:   constant work.m.atan0 = 0.0
-- CHECK-NEXT:   constant work.m.atan2a = 0.0
-- CHECK-NEXT:   constant work.m.atan2b = true
-- CHECK-NEXT:   constant work.m.atan2c = true
-- CHECK-NEXT:   constant work.m.atan2d = true
-- CHECK-NEXT:   constant work.m.sinh0 = 0.0
-- CHECK-NEXT:   constant work.m.cosh0 = 1.0
-- CHECK-NEXT:   constant work.m.tanh0 = 0.0
-- CHECK-NEXT:   constant work.m.asinh0 = 0.0
-- CHECK-NEXT:   constant work.m.acosh1 = 0.0
-- CHECK-NEXT:   constant work.m.atanh0 = 0.0
-- CHECK-NEXT:   constant work.m.sin_2pi = 0.0
-- CHECK-NEXT:   constant work.m.cos_2pi = 1.0
-- CHECK-NEXT:   constant work.m.ceil_m = -2.0
-- CHECK-NEXT:   constant work.m.floor_p = 2.0
-- CHECK-NEXT:   constant work.m.trunc_m = -2.0
-- CHECK-NEXT:   constant work.m.round_h = -3.0
-- CHECK-NEXT:   constant work.m.sign_m = -1.0
-- CHECK-NEXT:   constant work.m.mod_pos = 1.5
-- CHECK-NEXT:   constant work.m.mod_neg = 0.5
-- CHECK-NEXT:   constant work.m.mod_negy = -0.5
-- CHECK-NEXT:   constant work.m.mod_tiny = 1.0
-- CHECK-NEXT:   constant work.m.e_sqrt = 0.0
-- CHECK-NEXT:   constant work.m.e_log = -1.7976931348623157e308
-- CHECK-NEXT:   constant work.m.e_mod = 0.0
-- CHECK-NEXT: t.vhd:2999..3009: warning[DT0412]: assertion violation of severity error: "X < 0.0 in SQRT(X)", in the call of sqrt
-- CHECK-NEXT: <ieee>/math_real-body.vhdl:16597..16701: note: reported here
-- CHECK-NEXT: t.vhd:3038..3046: warning[DT0412]: assertion violation of severity error: "X <= 0.0 in LOG(X)", in the call of log
-- CHECK-NEXT: <ieee>/math_real-body.vhdl:40955..41059: note: reported here
-- CHECK-NEXT: t.vhd:3075..3090: warning[DT0412]: assertion violation of severity error: "MOD(X, 0.0) is undefined", in the call of "mod"
-- CHECK-NEXT: <ieee>/math_real-body.vhdl:12866..12976: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.math_real.all;
package m is
  constant floor0 : real := floor(0.0);
  constant round0 : real := round(0.0);
  constant trunc0 : real := trunc(0.0);
  constant max_eq : real := realmax(2.0, 2.0);
  constant min_eq : real := realmin(-3.0, -3.0);
  constant sqrt0 : real := sqrt(0.0);
  constant sqrt1 : real := sqrt(1.0);
  constant cbrt0 : real := cbrt(0.0);
  constant cbrt1 : real := cbrt(1.0);
  constant cbrtm1 : real := cbrt(-1.0);
  constant ipow0 : real := 3 ** 0.0;
  constant ipowz : real := 0 ** 2.5;
  constant ipow1 : real := 7 ** 1.0;
  constant ipow1y : real := 1 ** 3.3;
  constant rpow0 : real := 3.5 ** 0.0;
  constant rpowz : real := 0.0 ** 2.5;
  constant rpow1 : real := 7.25 ** 1.0;
  constant rpow1y : real := 1.0 ** 3.3;
  constant exp0 : real := exp(0.0);
  constant exp1 : boolean := exp(1.0) = math_e;
  constant expm1 : boolean := exp(-1.0) = math_1_over_e;
  constant expbig : real := exp(-1000.0);
  constant log1 : real := log(1.0);
  constant loge : real := log(math_e);
  constant log2_1 : real := log2(1.0);
  constant log2_2 : real := log2(2.0);
  constant log10_1 : real := log10(1.0);
  constant log10_10 : real := log10(10.0);
  constant logb1 : real := log(1.0, 3.0);
  constant logbb : real := log(3.0, 3.0);
  constant sin_pi : real := sin(math_pi);
  constant sin_0 : real := sin(0.0);
  constant sin_half : real := sin(math_pi_over_2);
  constant sin_3half : real := sin(3.0 * math_pi_over_2);
  constant cos_half : real := cos(math_pi_over_2);
  constant cos_0 : real := cos(0.0);
  constant cos_pi : real := cos(math_pi);
  constant tan_pi : real := tan(math_pi);
  constant asin0 : real := arcsin(0.0);
  constant asin1 : boolean := arcsin(1.0) = math_pi_over_2;
  constant asinm1 : boolean := arcsin(-1.0) = -math_pi_over_2;
  constant acos1 : real := arccos(1.0);
  constant acos0 : boolean := arccos(0.0) = math_pi_over_2;
  constant acosm1 : boolean := arccos(-1.0) = math_pi;
  constant atan0 : real := arctan(0.0);
  constant atan2a : real := arctan(0.0, 2.0);
  constant atan2b : boolean := arctan(0.0, -2.0) = math_pi;
  constant atan2c : boolean := arctan(2.0, 0.0) = math_pi_over_2;
  constant atan2d : boolean := arctan(-2.0, 0.0) = -math_pi_over_2;
  constant sinh0 : real := sinh(0.0);
  constant cosh0 : real := cosh(0.0);
  constant tanh0 : real := tanh(0.0);
  constant asinh0 : real := arcsinh(0.0);
  constant acosh1 : real := arccosh(1.0);
  constant atanh0 : real := arctanh(0.0);
  constant sin_2pi : real := sin(2.0 * math_pi);
  constant cos_2pi : real := cos(2.0 * math_pi);
  constant ceil_m : real := ceil(-2.5);
  constant floor_p : real := floor(2.5);
  constant trunc_m : real := trunc(-2.75);
  constant round_h : real := round(-2.5);
  constant sign_m : real := sign(-1.0e-300);
  constant mod_pos : real := "mod"(7.5, 2.0);
  constant mod_neg : real := "mod"(-7.5, 2.0);
  constant mod_negy : real := "mod"(7.5, -2.0);
  constant mod_tiny : real := "mod"(-5.0e-324, 1.0);
  constant e_sqrt : real := sqrt(-1.0);
  constant e_log : real := log(0.0);
  constant e_mod : real := "mod"(1.0, 0.0);
end package;
