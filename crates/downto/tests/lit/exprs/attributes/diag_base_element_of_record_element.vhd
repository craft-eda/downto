-- The base type's element of an array of records is a record type, which
-- is no prefix of 'ELEMENT (LRM 16.2.3). Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 51..61 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 51..52 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 60..61 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 97..103 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 97..98 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 102..103 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 130..136 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 130..131 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 135..136 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 170..207 a'base'element'element'element'length : error
-- CHECK-NEXT: t.vhd:170..207: error[DT0330]: the prefix of 'element must be an array, not record type r
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type r is record
    f : bit_vector(3 downto 0);
  end record;
  type m is array (0 to 1) of r;
  type a is array (0 to 1) of m;
  constant k : integer := a'base'element'element'element'length;
end package;
