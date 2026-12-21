-- An aggregate with others in a qualified expression of an unconstrained
-- array subtype (LRM 9.3.3.3 i); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..76 bit_vector'(others => '0') : std.standard.bit_vector qualified
-- CHECK-NEXT: 61..76 (others => '0') : error
-- CHECK-NEXT: 72..75 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:61..76: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant z : bit_vector(0 to 3) := bit_vector'(others => '0');
end;
