-- IEEE.FIXED_PKG, an instance of FIXED_GENERIC_PKG (LRM 16.10), evaluates
-- by interpreting the package body with the instance's generics: rounding
-- (`fixed_round`) and saturation (`fixed_saturate`) by default, wrap and
-- truncate when asked (`rwrap`, `rtr`, `ovw`), the index ranges each
-- operation gives its result (`hi`, `lo`, `dl`, `rlo`), conversion from
-- and to REAL, INTEGER and STD_LOGIC_VECTOR, shifts, SCALB, RECIPROCAL,
-- MOD and REM, comparison and the string forms. A metavalue operand
-- gives an all-'X' sum (`mva`). Warnings the body reports with severity
-- WARNING (`ovf`, `ovw`, `mva`) are not diagnostics. NVC 1.23.1 and GHDL
-- 6.1.0 print the same value for every constant, each as TO_SLV of it.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.fx package t.vhd
-- CHECK-NEXT:   constant work.fx.a = "11101100" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.b = "00101000" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.h = "010000000000" (0 downto -11)
-- CHECK-NEXT:   constant work.fx.u = "010111" (3 downto -2)
-- CHECK-NEXT:   constant work.fx.ui = "11001000" (7 downto 0)
-- CHECK-NEXT:   constant work.fx.si = "10011100" (7 downto 0)
-- CHECK-NEXT:   constant work.fx.sum = "000010100" (4 downto -4)
-- CHECK-NEXT:   constant work.fx.dif = "111000100" (4 downto -4)
-- CHECK-NEXT:   constant work.fx.prd = "1111110011100000" (7 downto -8)
-- CHECK-NEXT:   constant work.fx.quo = "1111111100000000" (8 downto -7)
-- CHECK-NEXT:   constant work.fx.ng = "000010100" (4 downto -4)
-- CHECK-NEXT:   constant work.fx.ab = "000010100" (4 downto -4)
-- CHECK-NEXT:   constant work.fx.usum = "0101110" (4 downto -2)
-- CHECK-NEXT:   constant work.fx.rsat = "0111" (1 downto -2)
-- CHECK-NEXT:   constant work.fx.rwrap = "1010" (1 downto -2)
-- CHECK-NEXT:   constant work.fx.rrnd = "00010" (3 downto -1)
-- CHECK-NEXT:   constant work.fx.rrnd2 = "00100" (3 downto -1)
-- CHECK-NEXT:   constant work.fx.rtr = "00011" (3 downto -1)
-- CHECK-NEXT:   constant work.fx.lt = true
-- CHECK-NEXT:   constant work.fx.eq = true
-- CHECK-NEXT:   constant work.fx.ra = -1.25
-- CHECK-NEXT:   constant work.fx.ia = 2
-- CHECK-NEXT:   constant work.fx.iar = 2
-- CHECK-NEXT:   constant work.fx.sa = "1110.1100" (1 to 9)
-- CHECK-NEXT:   constant work.fx.ha = "2.8" (1 to 3)
-- CHECK-NEXT:   constant work.fx.oa = "02.40" (1 to 5)
-- CHECK-NEXT:   constant work.fx.sh = "11110110" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.sl = "01010000" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.sc = "00101000" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.rec = "000010" (2 downto -3)
-- CHECK-NEXT:   constant work.fx.md = "00001000" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.rm = "11111100" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.mx = "00101000" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.ovf = "01111111" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.ovw = "01000000" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.slv = "11101100" (7 downto 0)
-- CHECK-NEXT:   constant work.fx.fs = "11101100" (3 downto -4)
-- CHECK-NEXT:   constant work.fx.mv = true
-- CHECK-NEXT:   constant work.fx.mva = "XXXXXXXXX" (4 downto -4)
-- CHECK-NEXT:   constant work.fx.hi = 4
-- CHECK-NEXT:   constant work.fx.lo = -8
-- CHECK-NEXT:   constant work.fx.dl = -7
-- CHECK-NEXT:   constant work.fx.rlo = -3
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.fixed_float_types.all;
use ieee.fixed_pkg.all;
package fx is
  constant a  : sfixed(3 downto -4) := to_sfixed(-1.25, 3, -4);
  constant b  : sfixed(3 downto -4) := to_sfixed(2.5, 3, -4);
  constant h  : sfixed(0 downto -11) := to_sfixed(0.5, 0, -11);
  constant u  : ufixed(3 downto -2) := to_ufixed(5.75, 3, -2);
  constant ui : ufixed(7 downto 0) := to_ufixed(200, 7, 0);
  constant si : sfixed(7 downto 0) := to_sfixed(-100, 7, 0);
  constant sum : sfixed(4 downto -4) := a + b;
  constant dif : sfixed(4 downto -4) := a - b;
  constant prd : sfixed(7 downto -8) := a * b;
  constant quo : sfixed(8 downto -7) := b / a;
  constant ng  : sfixed(4 downto -4) := -a;
  constant ab  : sfixed(4 downto -4) := abs a;
  constant usum : ufixed(4 downto -2) := u + u;
  constant rsat : sfixed(1 downto -2) := resize(b, 1, -2);
  constant rwrap : sfixed(1 downto -2) := resize(b, 1, -2, fixed_wrap, fixed_truncate);
  constant rrnd : sfixed(3 downto -1) := resize(to_sfixed(1.25, 3, -4), 3, -1);
  constant rrnd2 : sfixed(3 downto -1) := resize(to_sfixed(1.75, 3, -4), 3, -1);
  constant rtr : sfixed(3 downto -1) := resize(to_sfixed(1.75, 3, -4), 3, -1, fixed_saturate, fixed_truncate);
  constant lt  : boolean := a < b;
  constant eq  : boolean := a = to_sfixed(-1.25, 5, -6);
  constant ra  : real := to_real(a);
  constant ia  : integer := to_integer(b);
  constant iar : integer := to_integer(to_sfixed(2.5, 3, -4));
  constant sa  : string := to_string(a);
  constant ha  : string := to_hstring(b);
  constant oa  : string := to_ostring(b);
  constant sh  : sfixed(3 downto -4) := a sra 1;
  constant sl  : sfixed(3 downto -4) := b sll 1;
  constant sc  : sfixed(3 downto -4) := scalb(b, -1);
  constant rec : sfixed(2 downto -3) := reciprocal(to_sfixed(4.0, 3, -1));
  constant md  : sfixed(3 downto -4) := b mod to_sfixed(1.0, 3, -4);
  constant rm  : sfixed(3 downto -4) := a rem to_sfixed(1.0, 3, -4);
  constant mx  : sfixed(3 downto -4) := maximum(a, b);
  constant ovf : sfixed(3 downto -4) := to_sfixed(100.0, 3, -4);
  constant ovw : sfixed(3 downto -4) := to_sfixed(100.0, 3, -4, fixed_wrap);
  constant slv : std_logic_vector(7 downto 0) := to_slv(a);
  constant fs  : sfixed(3 downto -4) := to_sfixed(std_logic_vector'("11101100"), 3, -4);
  constant mv  : boolean := is_x(to_sfixed(std_logic_vector'("1110X100"), 3, -4));
  constant mva : sfixed(4 downto -4) := to_sfixed(std_logic_vector'("1110X100"), 3, -4) + b;
  constant hi  : integer := sum'high;
  constant lo  : integer := prd'low;
  constant dl  : integer := quo'low;
  constant rlo : integer := rec'low;
end package;
