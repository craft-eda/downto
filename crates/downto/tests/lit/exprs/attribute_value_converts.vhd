-- A universal attribute value converts implicitly like a literal (LRM
-- 9.3.6). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..55 x"00" : std.standard.bit_vector
-- CHECK-NEXT: 83..95 v'length + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 83..91 v'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 83..84 v : std.standard.bit_vector
-- CHECK-NEXT: 94..95 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant v : bit_vector(0 to 7) := x"00";
  constant c : integer := v'length + 1;
end;
