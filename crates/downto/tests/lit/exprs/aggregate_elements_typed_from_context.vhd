-- The type of an aggregate comes from its context alone, and determines
-- the type of each element (LRM 9.3.3.1).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..65 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 61..64 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant v : bit_vector(0 to 1) := (others => '0');
end;
