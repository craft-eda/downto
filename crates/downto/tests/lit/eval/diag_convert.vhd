-- A constant of a fully constrained subtype converts its initial value to
-- that subtype element by element (LRM 14.4.2.5): each element of an array
-- of arrays and each array element of a record takes the index range of
-- its element subtype, and a length that differs is an error (DT0401).
-- The ok_ constants are the clean twins; their elements become 3 downto 0.
-- GHDL 6.1.0 rejects each bad_ constant alone; NVC 1.23.1 accepts both.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.v package t.vhd
-- CHECK-NEXT:   type work.v.vec_list = array (<>)
-- CHECK-NEXT:   subtype work.v.nibbles = array (<>)
-- CHECK-NEXT:   constant work.v.src = ("1010" (0 to 3), "0110" (0 to 3)) (0 to 1)
-- CHECK-NEXT:   constant work.v.ok_list = ("1010" (3 downto 0), "0110" (3 downto 0)) (0 to 1)
-- CHECK-NEXT:   constant work.v.short = ("10" (0 to 1), "01" (0 to 1)) (0 to 1)
-- CHECK-NEXT:   constant work.v.bad_list : error
-- CHECK-NEXT:   constant work.v.wsrc = (f => "1010" (0 to 3))
-- CHECK-NEXT:   constant work.v.ok_word = (f => "1010" (3 downto 0))
-- CHECK-NEXT:   constant work.v.wshort = (f => "10" (0 to 1))
-- CHECK-NEXT:   constant work.v.bad_word : error
-- CHECK-NEXT: t.vhd:299..304: error[DT0401]: value of length 2 does not match the length 4 of bit_vector
-- CHECK-NEXT: t.vhd:551..557: error[DT0401]: value of length 2 does not match the length 4 of bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package v is
  type vec_list is array (natural range <>) of bit_vector;
  subtype nibbles is vec_list(open)(3 downto 0);
  constant src : vec_list := ("1010", "0110");
  constant ok_list : nibbles(0 to 1) := src;
  constant short : vec_list := ("10", "01");
  constant bad_list : nibbles(0 to 1) := short;
  type word is record
    f : bit_vector;
  end record;
  subtype word4 is word(f(3 downto 0));
  constant wsrc : word := (f => "1010");
  constant ok_word : word4 := wsrc;
  constant wshort : word := (f => "10");
  constant bad_word : word4 := wshort;
end package;
