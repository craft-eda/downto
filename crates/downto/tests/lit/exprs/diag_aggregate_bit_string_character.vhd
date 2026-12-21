-- A bit string literal element keeps a character that is not an extended
-- digit (LRM 15.8), and 'X' is no literal of BIT (LRM 9.3.2); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 34..40 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 34..35 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 39..40 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 56..62 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 56..57 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 61..62 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 87..115 (b"1010_0101", b"1010_X101") : work.p.rom
-- CHECK-NEXT: 88..100 b"1010_0101" : std.standard.bit_vector
-- CHECK-NEXT: 102..114 b"1010_X101" : error
-- CHECK-NEXT: t.vhd:102..114: error[DT0318]: 'X' is not a literal of bit, the element type of bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rom is array (0 to 1) of bit_vector(0 to 7);
  constant r : rom := (b"1010_0101", b"1010_X101");
end;
