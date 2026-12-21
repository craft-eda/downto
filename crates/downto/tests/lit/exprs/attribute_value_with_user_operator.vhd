-- With an INTEGER "+" imported, v'LENGTH + 1 in an INTEGER context calls
-- it: the universal "+" result would not convert (LRM 9.3.6, 12.4). Both
-- reference tools call the imported operator.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 131..137 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 131..132 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 136..137 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 142..147 x"00" : std.standard.bit_vector
-- CHECK-NEXT: 175..187 v'length + 1 : std.standard.integer via work.pk."+"
-- CHECK-NEXT: 175..183 v'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 175..176 v : std.standard.bit_vector
-- CHECK-NEXT: 186..187 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  function "+" (l, r : integer) return integer;
end package;
use work.pk.all;
package p is
  constant v : bit_vector(0 to 7) := x"00";
  constant c : integer := v'length + 1;
end;
