-- DT0401 marks array lengths that do not match, in a bit-string literal with a
-- length (LRM 15.8), the operands of a logical operator (9.2.2) and an
-- initial value (5.3.2.2). The ok_ constants are the clean twins. NVC
-- 1.23.1 and GHDL 6.1.0 reject every bad_ constant alone.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.ok_hex = "00011111" (7 downto 0)
-- CHECK-NEXT:   constant work.p.bad_hex : error
-- CHECK-NEXT:   constant work.p.ok_and = "1000" (3 downto 0)
-- CHECK-NEXT:   constant work.p.bad_and : error
-- CHECK-NEXT:   constant work.p.bad_cat : error
-- CHECK-NEXT: t.vhd:113..118: error[DT0401]: value of length 8 does not match the length 4 of bit_vector
-- CHECK-NEXT: t.vhd:232..247: error[DT0401]: the operands of and have lengths 4 and 2
-- CHECK-NEXT: t.vhd:288..299: error[DT0401]: value of length 4 does not match the length 3 of string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant ok_hex : bit_vector(7 downto 0) := x"1F";
  constant bad_hex : bit_vector(3 downto 0) := x"1F";
  constant ok_and : bit_vector(3 downto 0) := "1100" and "1010";
  constant bad_and : bit_vector(3 downto 0) := "1100" and "10";
  constant bad_cat : string(1 to 3) := "ab" & "cd";
end package;
