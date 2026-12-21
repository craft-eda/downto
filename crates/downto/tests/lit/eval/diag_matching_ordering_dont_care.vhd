-- A matching ordering operator of STD_ULOGIC with a '-' operand reports
-- the error LRM 9.2.3 gives as an assertion of severity ERROR, and still
-- returns the value its tables give. The report is a warning: it does not
-- make the design illegal, so the exit status stays 0. The ok_ constants
-- are the twins: matching equality and inequality, and BIT operands, take
-- '-' without a report. NVC 1.23.1 and GHDL 6.1.0 give the same values;
-- GHDL warns at analysis and NVC reports nothing.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.bad_lt = 'X'
-- CHECK-NEXT:   constant work.p.bad_le = '1'
-- CHECK-NEXT:   constant work.p.bad_gt = '0'
-- CHECK-NEXT:   constant work.p.bad_ge = 'X'
-- CHECK-NEXT:   constant work.p.ok_eq = '1'
-- CHECK-NEXT:   constant work.p.ok_ne = '0'
-- CHECK-NEXT:   constant work.p.ok_bit = '1'
-- CHECK-NEXT: t.vhd:90..100: warning[DT0407]: STD_LOGIC_1164: '-' operand for matching ordering operator (LRM 9.2.3, severity ERROR)
-- CHECK-NEXT: t.vhd:136..147: warning[DT0407]: STD_LOGIC_1164: '-' operand for matching ordering operator (LRM 9.2.3, severity ERROR)
-- CHECK-NEXT: t.vhd:183..193: warning[DT0407]: STD_LOGIC_1164: '-' operand for matching ordering operator (LRM 9.2.3, severity ERROR)
-- CHECK-NEXT: t.vhd:229..240: warning[DT0407]: STD_LOGIC_1164: '-' operand for matching ordering operator (LRM 9.2.3, severity ERROR)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  constant bad_lt : std_ulogic := '-' ?< '1';
  constant bad_le : std_ulogic := '0' ?<= '-';
  constant bad_gt : std_ulogic := '-' ?> '-';
  constant bad_ge : std_ulogic := 'U' ?>= '-';
  constant ok_eq : std_ulogic := '-' ?= '1';
  constant ok_ne : std_ulogic := '0' ?/= '-';
  constant ok_bit : bit := '0' ?< '1';
end package;
