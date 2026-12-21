-- DT0404 marks an integer raised to a negative power (LRM 9.2.8). The ok_
-- constants are the clean twins. NVC 1.23.1 and GHDL 6.1.0 reject bad_int.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.ok_real = 0.5
-- CHECK-NEXT:   constant work.p.ok_zero = 1
-- CHECK-NEXT:   constant work.p.bad_int : error
-- CHECK-NEXT: t.vhd:127..136: error[DT0404]: exponent -1 of an integer is negative; only a floating-point value may be raised to a negative power
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant ok_real : real := 2.0 ** (-1);
  constant ok_zero : integer := 2 ** 0;
  constant bad_int : integer := 2 ** (-1);
end package;
