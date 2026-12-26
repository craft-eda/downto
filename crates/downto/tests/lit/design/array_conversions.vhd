-- A conversion to an unconstrained array type keeps the index range of the
-- operand where both index types are integer types, and else has as many
-- elements from the left bound of the index subtype on (DS-9, LRM 9.3.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 4 downto 2) of type 1
-- CHECK-NEXT: type 3: digit = work.top(rtl).digit range 0 to 9
-- CHECK-NEXT: type 4: work.top(rtl).by_digit array (type 3 range 0 to 2) of type 1
-- CHECK-NEXT: type 5: letter = work.top(rtl).letter enumeration (a, b, c, d, e) range a to e
-- CHECK-NEXT: type 6: work.top(rtl).by_letter array (type 5 range b to d) of type 1
-- CHECK-NEXT: type 7: work.top(rtl).by_digit array (type 3 range 4 downto 2) of type 1
-- CHECK-NEXT: type 8: work.top(rtl).by_letter array (type 5 range a to c) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 0 to 2) of type 1
-- CHECK-NEXT: signal v : type 2, unresolved at
-- CHECK-NEXT: signal w : type 2, unresolved at
-- CHECK-NEXT: signal n : type 4, unresolved at
-- CHECK-NEXT: signal l : type 6, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: n <= v as type 7 as type 4
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: l <= v as type 8 as type 6
-- CHECK-NEXT: process in block 0: assignment on l at
-- CHECK-NEXT: w <= l as type 9 as type 2
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type digit is range 0 to 9;
  type letter is (a, b, c, d, e);
  type by_digit is array (digit range <>) of bit;
  type by_letter is array (letter range <>) of bit;
  signal v, w : bit_vector(4 downto 2);
  signal n : by_digit(0 to 2);
  signal l : by_letter(b to d);
begin
  n <= by_digit(v);
  l <= by_letter(v);
  w <= bit_vector(l);
end architecture;
