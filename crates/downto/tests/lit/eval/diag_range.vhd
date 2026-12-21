-- DT0400 marks a value, a bound or a concatenation result outside the
-- subtype it is converted to (LRM 5.2.1, 5.3.2.2, 9.2.5, 9.3.6); the index
-- subtype of word2 is the anonymous natural range 0 to 3 (5.3.2.1). The
-- ok_ constants are the clean twins. NVC 1.23.1 and GHDL 6.1.0 reject
-- every bad_ constant alone, except that NVC accepts bad_cat; both
-- report bad_cat2 as a length mismatch.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.small = range -8 to 7
-- CHECK-NEXT:   type work.p.idx = range 0 to 3
-- CHECK-NEXT:   type work.p.word = array (<>)
-- CHECK-NEXT:   type work.p.word2 = array (0 to 3)
-- CHECK-NEXT:   constant work.p.ok_nat = 0
-- CHECK-NEXT:   constant work.p.bad_nat : error
-- CHECK-NEXT:   subtype work.p.ok_sub = range 1 to 0
-- CHECK-NEXT:   subtype work.p.bad_sub : error
-- CHECK-NEXT:   constant work.p.ok_conv = 7
-- CHECK-NEXT:   constant work.p.bad_conv : error
-- CHECK-NEXT:   constant work.p.ok_cat = "1011" (0 to 3)
-- CHECK-NEXT:   constant work.p.bad_cat : error
-- CHECK-NEXT:   constant work.p.bad_cat2 : error
-- CHECK-NEXT:   constant work.p.bad_index : error
-- CHECK-NEXT: t.vhd:235..237: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:316..323: error[DT0400]: bound -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:396..404: error[DT0400]: value 8 is outside the range -8 to 7 of small
-- CHECK-NEXT: t.vhd:476..488: error[DT0400]: the concatenation of 5 elements has index range 0 to 4, outside the index subtype idx
-- CHECK-NEXT: t.vhd:521..533: error[DT0400]: the concatenation of 5 elements has index range 0 to 4, outside the index subtype integer range 0 to 3
-- CHECK-NEXT: t.vhd:569..576: error[DT0400]: bound -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type small is range -8 to 7;
  type idx is range 0 to 3;
  type word is array (idx range <>) of bit;
  type word2 is array (natural range 0 to 3) of bit;
  constant ok_nat : natural := 0;
  constant bad_nat : natural := -1;
  subtype ok_sub is natural range 1 to 0;
  subtype bad_sub is natural range -1 to 3;
  constant ok_conv : small := small(7);
  constant bad_conv : small := small(8);
  constant ok_cat : word := "10" & "11";
  constant bad_cat : word := "101" & "11";
  constant bad_cat2 : word2 := "101" & "11";
  constant bad_index : bit_vector(-1 to 0) := "00";
end package;
