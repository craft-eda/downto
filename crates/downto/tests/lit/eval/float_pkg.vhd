-- IEEE.FLOAT_PKG, an instance of FLOAT_GENERIC_PKG (LRM 16.11), evaluates
-- by interpreting the package body with the instance's generics: round to
-- nearest by default and each other rounding style when asked (`tz`,
-- `tinf`, `tneg`), denormals unless the call turns them off (`den`, `ud`),
-- arithmetic, MAC, SQRT, SCALB, LOGB, RECIPROCAL, MOD and REM, resizing
-- with overflow to infinity (`big`), classification, conversion from and
-- to REAL, INTEGER and STD_LOGIC_VECTOR and the string forms. NVC 1.23.1
-- prints the same value for every constant, each as TO_SLV of it; GHDL
-- 6.1.0 stops with an internal error elaborating the printing design.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.fl package t.vhd
-- CHECK-NEXT:   constant work.fl.one = "00111111100000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.x = "00111111110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.y = "10111110110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.s = "00111111100100000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.d = "00111111111100000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.p = "10111111000100000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.q = "11000000100000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.tenth = "00111101110011001100110011001101" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.tz = "00111101110011001100110011001100" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.tinf = "00111101110011001100110011001101" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.tneg = "00111101110011001100110011001100" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.fi = "01000000111000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.h = "0100001001001000" (5 downto -10)
-- CHECK-NEXT:   constant work.fl.rx = 1.5
-- CHECK-NEXT:   constant work.fl.rq = -4.0
-- CHECK-NEXT:   constant work.fl.ix = 2
-- CHECK-NEXT:   constant work.fl.iq = 2
-- CHECK-NEXT:   constant work.fl.cx = neg_normal
-- CHECK-NEXT:   constant work.fl.ng = true
-- CHECK-NEXT:   constant work.fl.lt = true
-- CHECK-NEXT:   constant work.fl.eq = true
-- CHECK-NEXT:   constant work.fl.ab = "00111110110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.mn = "10111111110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.sx = "0:01111111:10000000000000000000000" (1 to 34)
-- CHECK-NEXT:   constant work.fl.hx = "3FC00000" (1 to 8)
-- CHECK-NEXT:   constant work.fl.rs = "0011111000000000" (5 downto -10)
-- CHECK-NEXT:   constant work.fl.big = "0111110000000000" (5 downto -10)
-- CHECK-NEXT:   constant work.fl.sq = "00111111101101010000010011110011" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.sl = "00111111110000000000000000000000" (31 downto 0)
-- CHECK-NEXT:   constant work.fl.sc = "01000001010000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.lg = 3
-- CHECK-NEXT:   constant work.fl.rc = "00111110100000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.ma = "00111110111000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.md = "00111111110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.rm = "00111111110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.den = "00000000000000010001011011000010" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.ud = "00000000000000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.hi = 8
-- CHECK-NEXT:   constant work.fl.lo = -23
-- CHECK-NEXT:   constant work.fl.mx = "00111111110000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.fl.fs = "00111111110000000000000000000000" (8 downto -23)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_float_types.all;
use ieee.float_pkg.all;
package fl is
  constant one  : float32 := to_float(1.0);
  constant x    : float32 := to_float(1.5, 8, 23);
  constant y    : float32 := to_float(-0.375, 8, 23);
  constant s    : float32 := x + y;
  constant d    : float32 := x - y;
  constant p    : float32 := x * y;
  constant q    : float32 := x / y;
  constant tenth : float32 := to_float(0.1, 8, 23);
  constant tz   : float32 := to_float(0.1, 8, 23, round_zero);
  constant tinf : float32 := to_float(0.1, 8, 23, round_inf);
  constant tneg : float32 := to_float(0.1, 8, 23, round_neginf);
  constant fi   : float32 := to_float(7, 8, 23);
  constant h    : float(5 downto -10) := to_float(3.14159, 5, 10);
  constant rx   : real := to_real(x);
  constant rq   : real := to_real(q);
  constant ix   : integer := to_integer(x);
  constant iq   : integer := to_integer(to_float(2.5, 8, 23));
  constant cx   : valid_fpstate := classfp(y);
  constant ng   : boolean := is_negative(y);
  constant lt   : boolean := y < x;
  constant eq   : boolean := x = to_float(1.5);
  constant ab   : float32 := abs y;
  constant mn   : float32 := -x;
  constant sx   : string := to_string(x);
  constant hx   : string := to_hstring(x);
  constant rs   : float(5 downto -10) := resize(x, 5, 10);
  constant big  : float(5 downto -10) := resize(to_float(1.0e10, 8, 23), 5, 10);
  constant sq   : float32 := sqrt(to_float(2.0));
  constant sl   : std_logic_vector(31 downto 0) := to_slv(x);
  constant sc   : float32 := scalb(x, 3);
  constant lg   : integer := logb(to_float(10.0));
  constant rc   : float32 := reciprocal(to_float(4.0));
  constant ma   : float32 := mac(x, y, one);
  constant md   : float32 := to_float(7.5) mod to_float(2.0);
  constant rm   : float32 := to_float(7.5) rem to_float(2.0);
  constant den  : float32 := to_float(1.0e-40, 8, 23);
  constant ud   : float32 := to_float(1.0e-40, 8, 23, round_nearest, false);
  constant hi   : integer := x'high;
  constant lo   : integer := x'low;
  constant mx   : float32 := maximum(x, y);
  constant fs   : float32 := to_float(std_logic_vector'(x"3FC00000"), 8, 23);
end package;
