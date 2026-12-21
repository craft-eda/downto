-- DT0402 marks division by zero for "/", "mod" and "rem" of integers, reals and
-- physical values (LRM 9.2.7). The ok_ constant is the clean twin. NVC
-- 1.23.1 and GHDL 6.1.0 reject every bad_ constant alone.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.ok_div = 7
-- CHECK-NEXT:   constant work.p.bad_div : error
-- CHECK-NEXT:   constant work.p.bad_mod : error
-- CHECK-NEXT:   constant work.p.bad_rem : error
-- CHECK-NEXT:   constant work.p.bad_real : error
-- CHECK-NEXT:   constant work.p.bad_time : error
-- CHECK-NEXT:   constant work.p.bad_ratio : error
-- CHECK-NEXT: t.vhd:83..88: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:122..129: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:163..170: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:202..211: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:243..251: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:287..298: error[DT0402]: division by zero
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant ok_div : integer := 7 / 1;
  constant bad_div : integer := 7 / 0;
  constant bad_mod : integer := 7 mod 0;
  constant bad_rem : integer := 7 rem 0;
  constant bad_real : real := 1.0 / 0.0;
  constant bad_time : time := 1 ns / 0;
  constant bad_ratio : integer := 1 ns / 0 ns;
end package;
