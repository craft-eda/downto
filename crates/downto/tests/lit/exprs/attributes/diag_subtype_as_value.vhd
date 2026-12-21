-- 'SUBTYPE denotes a subtype, not a value (LRM 16.2.2); both reference
-- tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..56 "0000" : std.standard.bit_vector
-- CHECK-NEXT: 89..98 v'subtype : error
-- CHECK-NEXT: t.vhd:89..98: error[DT0330]: attribute 'subtype denotes a subtype, not a value
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant v : bit_vector(0 to 3) := "0000";
  constant bad : bit_vector := v'subtype;
end;
