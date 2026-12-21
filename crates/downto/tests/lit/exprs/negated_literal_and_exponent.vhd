-- -1 is the INTEGER negation of a converted literal; 2 ** 3 in MY_INT and
-- 2.0 ** 3 in REAL use the exponentiation of the required type (LRM
-- 9.2.8, 9.3.6). Both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..44 0 to 100 : universal_integer range
-- CHECK-NEXT: 36..37 0 : universal_integer
-- CHECK-NEXT: 41..44 100 : universal_integer
-- CHECK-NEXT: 72..74 -1 : std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 73..74 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 101..107 2 ** 3 : work.p.my_int via implicit "**" [work.p.my_int, std.standard.integer] of work.p.my_int
-- CHECK-NEXT: 101..102 2 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 106..107 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 132..140 2.0 ** 3 : std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- CHECK-NEXT: 132..135 2.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 139..140 3 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  constant a : integer := -1;
  constant b : my_int := 2 ** 3;
  constant c : real := 2.0 ** 3;
end;
