-- The functions of NUMERIC_STD with intrinsics return what the package
-- body returns (LRM 16.8.5): results are `N - 1 downto 0` whatever the
-- operands' bounds; a null operand gives the null `0 downto 1` (NAU, NAS)
-- or, for TO_INTEGER, 0; an operand with an element other than '0', '1',
-- 'L' or 'H' makes "+", "-", "*", "abs" and unary "-" all 'X', TO_INTEGER
-- 0 and the relational operators FALSE, or TRUE for "/=". "+" and "-"
-- are as long as the longer operand and wrap; an integer operand is first
-- converted to the other operand's length, truncated (`ssub_int`,
-- `mul_int`); "*" is as long as both operands together; the most negative
-- value is its own negation and absolute value. TO_UNSIGNED and TO_SIGNED
-- keep the low bits; RESIZE of SIGNED keeps the sign and copies
-- metavalues. Relational operators compare values, so an integer too wide
-- for the vector is unequal. SHIFT_RIGHT of SIGNED is arithmetic and, for
-- a count of 0, returns its argument itself with its own bounds
-- (`shr_s0`); "sll" of SIGNED by a negative count shifts right logically,
-- "sla" arithmetically. With --no-intrinsics the bodies give the same
-- output.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.n package t.vhd
-- CHECK-NEXT:   constant work.n.u4 = "1011" (0 to 3)
-- CHECK-NEXT:   constant work.n.u2 = "11" (7 downto 6)
-- CHECK-NEXT:   constant work.n.ux = "10U1" (3 downto 0)
-- CHECK-NEXT:   constant work.n.uh = "1H0L" (3 downto 0)
-- CHECK-NEXT:   constant work.n.un = "" (1 to 0)
-- CHECK-NEXT:   constant work.n.s4 = "1000" (3 downto 0)
-- CHECK-NEXT:   constant work.n.s3 = "011" (2 to 4)
-- CHECK-NEXT:   constant work.n.sw = "1011" (3 to 6)
-- CHECK-NEXT:   constant work.n.sx = "X011" (3 downto 0)
-- CHECK-NEXT:   constant work.n.add = "1110" (3 downto 0)
-- CHECK-NEXT:   constant work.n.add_x = "XXXX" (3 downto 0)
-- CHECK-NEXT:   constant work.n.add_hl = "1101" (3 downto 0)
-- CHECK-NEXT:   constant work.n.add_null = "" (0 downto 1)
-- CHECK-NEXT:   constant work.n.add_e = "1100" (3 downto 0)
-- CHECK-NEXT:   constant work.n.sub_wrap = "1000" (3 downto 0)
-- CHECK-NEXT:   constant work.n.sub_nat = "00" (1 downto 0)
-- CHECK-NEXT:   constant work.n.sadd = "1011" (3 downto 0)
-- CHECK-NEXT:   constant work.n.ssub_int = "000" (2 downto 0)
-- CHECK-NEXT:   constant work.n.mul_u = "100001" (5 downto 0)
-- CHECK-NEXT:   constant work.n.mul_s = "1101000" (6 downto 0)
-- CHECK-NEXT:   constant work.n.mul_x = "XXXXXX" (5 downto 0)
-- CHECK-NEXT:   constant work.n.mul_int = "0011" (3 downto 0)
-- CHECK-NEXT:   constant work.n.neg_min = "1000" (3 downto 0)
-- CHECK-NEXT:   constant work.n.abs_min = "1000" (3 downto 0)
-- CHECK-NEXT:   constant work.n.abs_x = "XXXX" (3 downto 0)
-- CHECK-NEXT:   constant work.n.ti_u = 11
-- CHECK-NEXT:   constant work.n.ti_s = -8
-- CHECK-NEXT:   constant work.n.ti_x = 0
-- CHECK-NEXT:   constant work.n.ti_null = 0
-- CHECK-NEXT:   constant work.n.tu_trunc = "00101100" (7 downto 0)
-- CHECK-NEXT:   constant work.n.ts_neg = "11111" (4 downto 0)
-- CHECK-NEXT:   constant work.n.ts_trunc = "11001000" (7 downto 0)
-- CHECK-NEXT:   constant work.n.tu_zero = "" (0 downto 1)
-- CHECK-NEXT:   constant work.n.tu_res = "0110" (3 downto 0)
-- CHECK-NEXT:   constant work.n.rs_ext = "000011" (5 downto 0)
-- CHECK-NEXT:   constant work.n.rs_cut = "111" (2 downto 0)
-- CHECK-NEXT:   constant work.n.rs_x = "XXX011" (5 downto 0)
-- CHECK-NEXT:   constant work.n.ru_cut = "11" (1 downto 0)
-- CHECK-NEXT:   constant work.n.ru_null = "000" (2 downto 0)
-- CHECK-NEXT:   constant work.n.lt = true
-- CHECK-NEXT:   constant work.n.lt_s = true
-- CHECK-NEXT:   constant work.n.eq_wide = false
-- CHECK-NEXT:   constant work.n.gt_int = true
-- CHECK-NEXT:   constant work.n.le_x = false
-- CHECK-NEXT:   constant work.n.ne_x = true
-- CHECK-NEXT:   constant work.n.eq_null = false
-- CHECK-NEXT:   constant work.n.ne_null = true
-- CHECK-NEXT:   constant work.n.shl = "0110" (3 downto 0)
-- CHECK-NEXT:   constant work.n.shr_s = "1110" (3 downto 0)
-- CHECK-NEXT:   constant work.n.shr_s0 = "1011" (3 to 6)
-- CHECK-NEXT:   constant work.n.rol_u = "0111" (3 downto 0)
-- CHECK-NEXT:   constant work.n.sll_neg_s = "0101" (3 downto 0)
-- CHECK-NEXT:   constant work.n.sla_neg_s = "1101" (3 downto 0)
-- CHECK-NEXT:   constant work.n.sra_u = "0101" (3 downto 0)
-- CHECK-NEXT:   constant work.n.sh_null = "" (0 downto 1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package n is
  constant u4 : unsigned(0 to 3) := "1011";
  constant u2 : unsigned(7 downto 6) := "11";
  constant ux : unsigned(3 downto 0) := "10U1";
  constant uh : unsigned(3 downto 0) := "1H0L";
  constant un : unsigned(1 to 0) := "";
  constant s4 : signed(3 downto 0) := "1000";
  constant s3 : signed(2 to 4) := "011";
  constant sw : signed(3 to 6) := "1011";
  constant sx : signed(3 downto 0) := "X011";
  constant add : unsigned := u4 + u2;
  constant add_x : unsigned := u2 + ux;
  constant add_hl : unsigned := uh + 1;
  constant add_null : unsigned := un + u4;
  constant add_e : unsigned := u4 + 'H';
  constant sub_wrap : unsigned := u2 - u4;
  constant sub_nat : unsigned := 3 - u2;
  constant sadd : signed := s4 + s3;
  constant ssub_int : signed := s3 - (-5);
  constant mul_u : unsigned := u4 * u2;
  constant mul_s : signed := s4 * s3;
  constant mul_x : unsigned := ux * u2;
  constant mul_int : unsigned := u2 * 5;
  constant neg_min : signed := - s4;
  constant abs_min : signed := abs s4;
  constant abs_x : signed := abs sx;
  constant ti_u : natural := to_integer(u4);
  constant ti_s : integer := to_integer(s4);
  constant ti_x : natural := to_integer(ux);
  constant ti_null : integer := to_integer(un);
  constant tu_trunc : unsigned := to_unsigned(300, 8);
  constant ts_neg : signed := to_signed(-1, 5);
  constant ts_trunc : signed := to_signed(200, 8);
  constant tu_zero : unsigned := to_unsigned(7, 0);
  constant tu_res : unsigned := to_unsigned(6, u4);
  constant rs_ext : signed := resize(s3, 6);
  constant rs_cut : signed := resize(sw, 3);
  constant rs_x : signed := resize(sx, 6);
  constant ru_cut : unsigned := resize(u4, 2);
  constant ru_null : unsigned := resize(un, 3);
  constant lt : boolean := u2 < u4;
  constant lt_s : boolean := s4 < s3;
  constant eq_wide : boolean := u2 = 1027;
  constant gt_int : boolean := s3 > -9;
  constant le_x : boolean := ux <= u4;
  constant ne_x : boolean := ux /= u4;
  constant eq_null : boolean := un = un;
  constant ne_null : boolean := un /= un;
  constant shl : unsigned := shift_left(u4, 1);
  constant shr_s : signed := shift_right(sw, 2);
  constant shr_s0 : signed := shift_right(sw, 0);
  constant rol_u : unsigned := rotate_left(u4, 5);
  constant sll_neg_s : signed := sw sll -1;
  constant sla_neg_s : signed := sw sla -1;
  constant sra_u : unsigned := u4 sra 1;
  constant sh_null : unsigned := shift_left(un, 2);
end package;
