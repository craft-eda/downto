-- INTEGER and BIT_VECTOR are not closely related (LRM 9.3.6); both
-- reference tools reject the conversion.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..40 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 68..74 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 68..69 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 73..74 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 79..92 bit_vector(i) : std.standard.bit_vector conversion
-- CHECK-NEXT: 90..91 i : error
-- CHECK-NEXT: t.vhd:90..91: error[DT0317]: an expression of type integer cannot be converted to bit_vector: the types are not closely related
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant i : integer := 3;
  constant v : bit_vector(0 to 1) := bit_vector(i);
end;
