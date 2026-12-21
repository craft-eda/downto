-- Integer arithmetic at the edges of the 32-bit INTEGER base range: the
-- signs of "/", "mod" and "rem" (LRM 9.2.7), "**" with a non-negative
-- exponent (9.2.8), "abs", MINIMUM and MAXIMUM (5.2.6). NVC 1.23.1 and
-- GHDL 6.1.0 report the same value for every constant.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.add = 2147483647
-- CHECK-NEXT:   constant work.p.sub = -2147483648
-- CHECK-NEXT:   constant work.p.mul = 2147395600
-- CHECK-NEXT:   constant work.p.div_pos = 3
-- CHECK-NEXT:   constant work.p.div_neg = -3
-- CHECK-NEXT:   constant work.p.div_neg_r = -3
-- CHECK-NEXT:   constant work.p.rem_1 = 2
-- CHECK-NEXT:   constant work.p.rem_2 = -2
-- CHECK-NEXT:   constant work.p.rem_3 = -2
-- CHECK-NEXT:   constant work.p.rem_4 = 2
-- CHECK-NEXT:   constant work.p.mod_1 = 2
-- CHECK-NEXT:   constant work.p.mod_2 = 1
-- CHECK-NEXT:   constant work.p.mod_3 = -2
-- CHECK-NEXT:   constant work.p.mod_4 = -1
-- CHECK-NEXT:   constant work.p.neg_rem = -1
-- CHECK-NEXT:   constant work.p.pow_1 = 1073741824
-- CHECK-NEXT:   constant work.p.pow_2 = -2147483648
-- CHECK-NEXT:   constant work.p.pow_0 = 1
-- CHECK-NEXT:   constant work.p.abs_1 = 2147483647
-- CHECK-NEXT:   constant work.p.hi = 2147483647
-- CHECK-NEXT:   constant work.p.lo = -2147483648
-- CHECK-NEXT:   constant work.p.nat = 2147483647
-- CHECK-NEXT:   constant work.p.minmax = -1
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant add : integer := 2147483646 + 1;
  constant sub : integer := -2147483647 - 1;
  constant mul : integer := 46340 * 46340;
  constant div_pos : integer := 7 / 2;
  constant div_neg : integer := (-7) / 2;
  constant div_neg_r : integer := 7 / (-2);
  constant rem_1 : integer := 5 rem 3;
  constant rem_2 : integer := (-5) rem 3;
  constant rem_3 : integer := (-5) rem (-3);
  constant rem_4 : integer := 5 rem (-3);
  constant mod_1 : integer := 5 mod 3;
  constant mod_2 : integer := (-5) mod 3;
  constant mod_3 : integer := (-5) mod (-3);
  constant mod_4 : integer := 5 mod (-3);
  constant neg_rem : integer := -5 rem 2;
  constant pow_1 : integer := 2 ** 30;
  constant pow_2 : integer := (-2) ** 31;
  constant pow_0 : integer := 0 ** 0;
  constant abs_1 : integer := abs (-2147483647);
  constant hi : integer := integer'high;
  constant lo : integer := integer'low;
  constant nat : natural := natural'high;
  constant minmax : integer := minimum(3, -4) + maximum(3, -4);
end package;
