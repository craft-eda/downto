-- DT0403 marks results outside the base range of their type (LRM 5.2.3.1,
-- 5.2.4.1, 5.2.5.1, 9.3.6); INTEGER is 32-bit, TIME 64-bit. The ok_
-- constants are the clean twins. GHDL 6.1.0 rejects every bad_ constant
-- alone, crashing on bad_time and bad_phys_real; NVC 1.23.1 accepts
-- bad_inner, bad_time and bad_phys_real.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.ok_add = 2147483647
-- CHECK-NEXT:   constant work.p.bad_add : error
-- CHECK-NEXT:   constant work.p.bad_inner : error
-- CHECK-NEXT:   constant work.p.bad_neg : error
-- CHECK-NEXT:   constant work.p.bad_abs : error
-- CHECK-NEXT:   constant work.p.bad_pow : error
-- CHECK-NEXT:   constant work.p.bad_time : error
-- CHECK-NEXT:   constant work.p.ok_phys_real = 2500000000000 fs
-- CHECK-NEXT:   constant work.p.bad_phys_real : error
-- CHECK-NEXT:   constant work.p.bad_real : error
-- CHECK-NEXT:   constant work.p.bad_conv : error
-- CHECK-NEXT: t.vhd:98..114: error[DT0403]: the result of "+" is not a value of its type
-- CHECK-NEXT: t.vhd:150..166: error[DT0403]: the result of "+" is not a value of its type
-- CHECK-NEXT: t.vhd:204..216: error[DT0403]: the result of "-" is not a value of its type
-- CHECK-NEXT: t.vhd:250..265: error[DT0403]: the result of "abs" is not a value of its type
-- CHECK-NEXT: t.vhd:299..306: error[DT0403]: the result of "**" is not a value of its type
-- CHECK-NEXT: t.vhd:338..354: error[DT0403]: the result of "+" is not a value of its type
-- CHECK-NEXT: t.vhd:437..452: error[DT0403]: the result of "*" is not a value of its type
-- CHECK-NEXT: t.vhd:484..498: error[DT0403]: the result of "*" is not a value of its type
-- CHECK-NEXT: t.vhd:533..547: error[DT0403]: the result of the conversion is not a value of its type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant ok_add : integer := integer'high - 1 + 1;
  constant bad_add : integer := integer'high + 1;
  constant bad_inner : integer := integer'high + 1 - 1;
  constant bad_neg : integer := -integer'low;
  constant bad_abs : integer := abs integer'low;
  constant bad_pow : integer := 2 ** 31;
  constant bad_time : time := time'high + 1 fs;
  constant ok_phys_real : time := 1 ms * 2.5;
  constant bad_phys_real : time := time'high * 1.5;
  constant bad_real : real := 1.0e308 * 10.0;
  constant bad_conv : integer := integer(3.0e9);
end package;
