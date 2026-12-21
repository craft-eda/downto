-- Matching relational operators on BIT and STD_ULOGIC, scalar and array
-- (LRM 9.2.3); '-' matches anything. NVC 1.23.1 and GHDL 6.1.0 report the
-- same values.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.b_eq = '1'
-- CHECK-NEXT:   constant work.p.b_lt = '1'
-- CHECK-NEXT:   constant work.p.b_ge = '0'
-- CHECK-NEXT:   constant work.p.u_h1 = '1'
-- CHECK-NEXT:   constant work.p.u_z1 = 'X'
-- CHECK-NEXT:   constant work.p.u_dash = '1'
-- CHECK-NEXT:   constant work.p.u_ne = '0'
-- CHECK-NEXT:   constant work.p.u_lt = '1'
-- CHECK-NEXT:   constant work.p.u_le = '0'
-- CHECK-NEXT:   constant work.p.u_gt = 'X'
-- CHECK-NEXT:   constant work.p.v_eq = '1'
-- CHECK-NEXT:   constant work.p.v_ne = 'X'
-- CHECK-NEXT:   constant work.p.bv_eq = '1'
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  constant b_eq : bit := '1' ?= '1';
  constant b_lt : bit := '0' ?< '1';
  constant b_ge : bit := '0' ?>= '1';
  constant u_h1 : std_ulogic := 'H' ?= '1';
  constant u_z1 : std_ulogic := 'Z' ?= '1';
  constant u_dash : std_ulogic := '-' ?= 'U';
  constant u_ne : std_ulogic := 'L' ?/= '0';
  constant u_lt : std_ulogic := 'L' ?< 'H';
  constant u_le : std_ulogic := '1' ?<= '0';
  constant u_gt : std_ulogic := 'X' ?> '0';
  constant v_eq : std_ulogic := std_ulogic_vector'("1H0") ?= "11L";
  constant v_ne : std_ulogic := std_ulogic_vector'("1Z") ?/= "11";
  constant bv_eq : bit := bit_vector'("10") ?= "10";
end package;
