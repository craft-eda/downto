-- String and bit-string literal bounds (LRM 9.3.2, 15.8), concatenation
-- bounds from the index subtype's left bound (9.2.5), slices, logical
-- operators, reductions and shifts on arrays (9.2.2, 9.2.4), array
-- ordering (9.2.3) and array attributes (16.2.3). The concatenation of two
-- null arrays is the right operand, bounds included (9.2.5 a), so cat_nn
-- is "" (2 to 1). An apostrophe is a character of a string like any other.
-- NVC 1.23.1 and GHDL 6.1.0 report the same values and bounds, except
-- that NVC rejects cat_null and cat_nn.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.s = "abc" (1 to 3)
-- CHECK-NEXT:   constant work.p.empty = "" (1 to 0)
-- CHECK-NEXT:   constant work.p.bv = "10100101" (7 downto 0)
-- CHECK-NEXT:   constant work.p.bs = "10" (0 to 1)
-- CHECK-NEXT:   constant work.p.oct = "000111" (0 to 5)
-- CHECK-NEXT:   constant work.p.cat_aa = "1001" (0 to 3)
-- CHECK-NEXT:   constant work.p.cat_ae = "abcd" (1 to 4)
-- CHECK-NEXT:   constant work.p.cat_ee = "xy" (1 to 2)
-- CHECK-NEXT:   constant work.p.cat_null = "" (1 to 0)
-- CHECK-NEXT:   constant work.p.n1 = "" (3 to 2)
-- CHECK-NEXT:   constant work.p.n2 = "" (2 to 1)
-- CHECK-NEXT:   constant work.p.cat_nn = "" (2 to 1)
-- CHECK-NEXT:   constant work.p.ap = "'a'" (1 to 3)
-- CHECK-NEXT:   constant work.p.slice = "1001" (5 downto 2)
-- CHECK-NEXT:   constant work.p.elem = '1'
-- CHECK-NEXT:   constant work.p.ch = 'b'
-- CHECK-NEXT:   constant work.p.len = 8
-- CHECK-NEXT:   constant work.p.left = 5
-- CHECK-NEXT:   constant work.p.high = 7
-- CHECK-NEXT:   constant work.p.asc = true
-- CHECK-NEXT:   constant work.p.eq = true
-- CHECK-NEXT:   constant work.p.eq_bounds = true
-- CHECK-NEXT:   constant work.p.lt = true
-- CHECK-NEXT:   constant work.p.lt_null = true
-- CHECK-NEXT:   constant work.p.and_v = "1000" (3 downto 0)
-- CHECK-NEXT:   constant work.p.xor_s = "0011" (3 downto 0)
-- CHECK-NEXT:   constant work.p.not_v = "0011" (3 downto 0)
-- CHECK-NEXT:   constant work.p.red_and = '0'
-- CHECK-NEXT:   constant work.p.red_xor = '1'
-- CHECK-NEXT:   constant work.p.red_nor = '1'
-- CHECK-NEXT:   constant work.p.sll_1 = "0110" (3 downto 0)
-- CHECK-NEXT:   constant work.p.srl_1 = "0101" (3 downto 0)
-- CHECK-NEXT:   constant work.p.sla_1 = "0111" (3 downto 0)
-- CHECK-NEXT:   constant work.p.sra_2 = "1110" (3 downto 0)
-- CHECK-NEXT:   constant work.p.rol_1 = "0111" (3 downto 0)
-- CHECK-NEXT:   constant work.p.ror_m1 = "0111" (3 downto 0)
-- CHECK-NEXT:   constant work.p.sll_m1 = "0101" (3 downto 0)
-- CHECK-NEXT:   constant work.p.sll_9 = "0000" (3 downto 0)
-- CHECK-NEXT:   subtype work.p.byte = array (7 downto 0)
-- CHECK-NEXT:   constant work.p.byte_len = 8
-- CHECK-NEXT:   constant work.p.byte_low = 0
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant s : string := "abc";
  constant empty : string := "";
  constant bv : bit_vector(7 downto 0) := x"A5";
  constant bs : bit_vector := b"1_0";
  constant oct : bit_vector := 6x"7";
  constant cat_aa : bit_vector := "10" & "01";
  constant cat_ae : string := s & 'd';
  constant cat_ee : string := 'x' & 'y';
  constant cat_null : string := empty & empty;
  constant n1 : string := s(3 to 2);
  constant n2 : string := s(2 to 1);
  constant cat_nn : string := n1 & n2;
  constant ap : string := "'a'";
  constant slice : bit_vector := bv(5 downto 2);
  constant elem : bit := bv(7);
  constant ch : character := s(2);
  constant len : natural := bv'length;
  constant left : natural := slice'left;
  constant high : natural := bv'high;
  constant asc : boolean := s'ascending;
  constant eq : boolean := bv = x"A5";
  constant eq_bounds : boolean := slice = "1001";
  constant lt : boolean := "abc" < string'("abd");
  constant lt_null : boolean := empty < s;
  constant and_v : bit_vector(3 downto 0) := "1100" and "1010";
  constant xor_s : bit_vector(3 downto 0) := "1100" xor '1';
  constant not_v : bit_vector(3 downto 0) := not "1100";
  constant red_and : bit := and "1101";
  constant red_xor : bit := xor "1101";
  constant red_nor : bit := nor "0000";
  constant sll_1 : bit_vector(3 downto 0) := "1011" sll 1;
  constant srl_1 : bit_vector(3 downto 0) := "1011" srl 1;
  constant sla_1 : bit_vector(3 downto 0) := "1011" sla 1;
  constant sra_2 : bit_vector(3 downto 0) := "1011" sra 2;
  constant rol_1 : bit_vector(3 downto 0) := "1011" rol 1;
  constant ror_m1 : bit_vector(3 downto 0) := "1011" ror (-1);
  constant sll_m1 : bit_vector(3 downto 0) := "1011" sll (-1);
  constant sll_9 : bit_vector(3 downto 0) := "1011" sll 9;
  subtype byte is bit_vector(7 downto 0);
  constant byte_len : natural := byte'length;
  constant byte_low : natural := byte'low;
end package;
