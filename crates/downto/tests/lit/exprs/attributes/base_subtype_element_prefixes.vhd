-- 'BASE, 'SUBTYPE and 'ELEMENT denote types, so they are prefixes of
-- further attributes (LRM 16.2.2, 16.2.3); both reference tools accept
-- every one.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 44..50 0 to 9 : std.standard.integer range
-- CHECK-NEXT: 44..45 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 49..50 9 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 105..115 7 downto 0 : std.standard.integer range
-- CHECK-NEXT: 105..106 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 114..115 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 137..143 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 137..138 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 142..143 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 148..165 (others => x"00") : work.p.vec
-- CHECK-NEXT: 159..164 x"00" : std.standard.bit_vector
-- CHECK-NEXT: 194..207 idx'base'high : std.standard.integer attribute high
-- CHECK-NEXT: 236..252 v'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 281..297 vec'element'high : std.standard.integer attribute high
-- CHECK-NEXT: 326..342 v'subtype'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 370..387 idx'base'image(3) : std.standard.string attribute image
-- CHECK-NEXT: 385..386 3 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype idx is integer range 0 to 9;
  type vec is array (natural range <>) of bit_vector(7 downto 0);
  constant v : vec(0 to 3) := (others => x"00");
  constant c1 : integer := idx'base'high;
  constant c2 : integer := v'element'length;
  constant c3 : integer := vec'element'high;
  constant c4 : integer := v'subtype'length;
  constant c5 : string := idx'base'image(3);
end;
