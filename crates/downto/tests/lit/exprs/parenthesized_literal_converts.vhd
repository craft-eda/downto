-- A parenthesized literal converts like the literal. Both reference tools
-- accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..44 0 to 100 : universal_integer range
-- CHECK-NEXT: 36..37 0 : universal_integer
-- CHECK-NEXT: 41..44 100 : universal_integer
-- CHECK-NEXT: 72..81 (1) + (2) : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 72..75 (1) : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 73..74 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 78..81 (2) : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 79..80 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 108..111 (3) : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 109..110 3 : work.p.my_int (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  constant a : integer := (1) + (2);
  constant b : my_int := (3);
end;
