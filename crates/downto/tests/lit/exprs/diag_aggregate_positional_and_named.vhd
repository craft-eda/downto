-- An array aggregate mixes positional and named associations other than a
-- final others (LRM 9.3.3.3); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..85 ('1', '0', 3 => '0', others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 51..54 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 56..59 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 61..62 3 : error
-- CHECK-NEXT: 66..69 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 81..84 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: t.vhd:61..62: error[DT0319]: the element associations of an array aggregate must be all positional or all named, apart from a final others
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant v : bit_vector(0 to 3) := ('1', '0', 3 => '0', others => '1');
end;
