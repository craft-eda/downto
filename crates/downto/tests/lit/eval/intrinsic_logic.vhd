-- The functions of STD_LOGIC_1164 with intrinsics return what the package
-- body, the formal semantics of the package (LRM 16.7), returns: the
-- logical operators by their tables, on two scalars, two vectors, a vector
-- and a scalar either way, and as reductions folded from the right (`and`
-- of a null vector is '1', so `nand` gives '0'); vector results take the
-- bounds `1 to N` of the body's result variable, whatever the operands'
-- bounds; a negative shift count shifts the other way and a rotation count
-- is taken modulo the length; To_bitvector, To_StdLogicVector and TO_01
-- give `N - 1 downto 0`, and TO_01 maps the whole vector to XMAP when any
-- element is not '0', '1', 'L' or 'H'; the strength strippers give
-- `1 to N`; `??` is true for '1' and 'H'; Is_X finds 'U', 'X', 'Z', 'W'
-- and '-'. With --no-intrinsics the bodies give the same output.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.l package t.vhd
-- CHECK-NEXT:   constant work.l.a = "01XH" (3 downto 0)
-- CHECK-NEXT:   constant work.l.b = "0L1Z" (5 to 8)
-- CHECK-NEXT:   constant work.l.n = "" (1 to 0)
-- CHECK-NEXT:   constant work.l.s_and = '0'
-- CHECK-NEXT:   constant work.l.s_or = '1'
-- CHECK-NEXT:   constant work.l.s_xor = 'X'
-- CHECK-NEXT:   constant work.l.s_nand = '1'
-- CHECK-NEXT:   constant work.l.v_and = "00XX" (1 to 4)
-- CHECK-NEXT:   constant work.l.v_xnor = "10XX" (1 to 4)
-- CHECK-NEXT:   constant work.l.v_null = "" (1 to 0)
-- CHECK-NEXT:   constant work.l.vs_or = "01X1" (1 to 4)
-- CHECK-NEXT:   constant work.l.sv_nor = "110X" (1 to 4)
-- CHECK-NEXT:   constant work.l.v_not = "110X" (1 to 4)
-- CHECK-NEXT:   constant work.l.r_and = '0'
-- CHECK-NEXT:   constant work.l.r_nand_null = '0'
-- CHECK-NEXT:   constant work.l.r_xor = '1'
-- CHECK-NEXT:   constant work.l.r_or_null = '0'
-- CHECK-NEXT:   constant work.l.sh_l = "1XH0" (1 to 4)
-- CHECK-NEXT:   constant work.l.sh_r_neg = "001X" (1 to 4)
-- CHECK-NEXT:   constant work.l.ro_l = "1XH0" (1 to 4)
-- CHECK-NEXT:   constant work.l.ro_r_neg = "1XH0" (1 to 4)
-- CHECK-NEXT:   constant work.l.sh_big = "0000" (1 to 4)
-- CHECK-NEXT:   constant work.l.tb = "0101" (3 downto 0)
-- CHECK-NEXT:   constant work.l.tb_x = "0111" (3 downto 0)
-- CHECK-NEXT:   constant work.l.t_bit = '1'
-- CHECK-NEXT:   constant work.l.t_slv = "110" (2 downto 0)
-- CHECK-NEXT:   constant work.l.t_x01 = "001X" (1 to 4)
-- CHECK-NEXT:   constant work.l.t_x01z = "001Z" (1 to 4)
-- CHECK-NEXT:   constant work.l.t_ux01 = "UX1X" (1 to 4)
-- CHECK-NEXT:   constant work.l.t_01 = "0000" (3 downto 0)
-- CHECK-NEXT:   constant work.l.t_01_ok = "0110" (3 downto 0)
-- CHECK-NEXT:   constant work.l.t_01_s = 'H'
-- CHECK-NEXT:   constant work.l.c_h = true
-- CHECK-NEXT:   constant work.l.c_1 = false
-- CHECK-NEXT:   constant work.l.x_v = true
-- CHECK-NEXT:   constant work.l.x_s = true
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package l is
  constant a : std_ulogic_vector(3 downto 0) := "01XH";
  constant b : std_ulogic_vector(5 to 8) := "0L1Z";
  constant n : std_ulogic_vector(1 to 0) := "";
  constant s_and : std_ulogic := 'H' and 'L';
  constant s_or : std_ulogic := 'U' or '1';
  constant s_xor : std_ulogic := 'Z' xor '0';
  constant s_nand : std_ulogic := 'W' nand '0';
  constant v_and : std_ulogic_vector := a and b;
  constant v_xnor : std_ulogic_vector := a xnor b;
  constant v_null : std_ulogic_vector := n or n;
  constant vs_or : std_ulogic_vector := a or '0';
  constant sv_nor : std_ulogic_vector := '0' nor b;
  constant v_not : std_ulogic_vector := not b;
  constant r_and : std_ulogic := and a;
  constant r_nand_null : std_ulogic := nand n;
  constant r_xor : std_ulogic := xor "1101";
  constant r_or_null : std_ulogic := or n;
  constant sh_l : std_ulogic_vector := a sll 1;
  constant sh_r_neg : std_ulogic_vector := a sll -1;
  constant ro_l : std_ulogic_vector := a rol 5;
  constant ro_r_neg : std_ulogic_vector := a ror -1;
  constant sh_big : std_ulogic_vector := a srl 9;
  constant tb : bit_vector := to_bitvector(a);
  constant tb_x : bit_vector := to_bitvector(a, '1');
  constant t_bit : bit := to_bit('H');
  constant t_slv : std_logic_vector := to_stdlogicvector(bit_vector'("110"));
  constant t_x01 : std_ulogic_vector := to_x01(b);
  constant t_x01z : std_ulogic_vector := to_x01z(b);
  constant t_ux01 : std_ulogic_vector := to_ux01(std_ulogic_vector'("UWH-"));
  constant t_01 : std_ulogic_vector := to_01(b);
  constant t_01_ok : std_ulogic_vector := to_01(std_ulogic_vector'("LH10"));
  constant t_01_s : std_ulogic := to_01('Z', 'H');
  constant c_h : boolean := "??"('H');
  constant c_1 : boolean := "??"(std_ulogic'('L'));
  constant x_v : boolean := is_x(b);
  constant x_s : boolean := is_x('-');
end package;
