-- An attribute of an alias is one of the aliased name (LRM 8.6), here an
-- element, which no user-defined attribute takes. Both reference tools
-- reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 91..101 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 91..92 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 100..101 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 137..138 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 154..158 s(0) : std.standard.bit index
-- CHECK-NEXT: 154..155 s : std.standard.bit_vector
-- CHECK-NEXT: 156..157 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 186..192 el'lat : error
-- CHECK-NEXT: t.vhd:186..192: error[DT0330]: alias el denotes an element or slice of an object, which cannot be the prefix of a user-defined attribute
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute lat : integer;
  signal s : bit_vector(3 downto 0);
  attribute lat of s : signal is 1;
  alias el is s(0);
  constant k : integer := el'lat;
begin
end;
