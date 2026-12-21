-- The dimension of an array attribute is at most the number of
-- dimensions of the prefix (LRM 16.2.3); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..56 "0000" : std.standard.bit_vector
-- CHECK-NEXT: 84..95 v'length(2) : error
-- CHECK-NEXT: 84..92 v'length : error
-- CHECK-NEXT: 93..94 2 : universal_integer
-- CHECK-NEXT: t.vhd:84..92: error[DT0330]: dimension 2 does not exist: the prefix has 1 dimension
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant v : bit_vector(0 to 3) := "0000";
  constant c : integer := v'length(2);
end;
