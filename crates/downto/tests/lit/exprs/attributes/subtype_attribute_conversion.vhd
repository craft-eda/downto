-- 'SUBTYPE and 'ELEMENT denote subtypes (LRM 16.2.2, 16.2.3), so they
-- are the type mark of a conversion (LRM 9.3.6); both reference tools
-- accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..45 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 39..40 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 44..45 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..56 "0000" : std.standard.bit_vector
-- CHECK-NEXT: 87..99 v'subtype(v) : std.standard.bit_vector attribute subtype
-- CHECK-NEXT: 97..98 v : std.standard.bit_vector
-- CHECK-NEXT: 123..138 v'element(v(0)) : std.standard.bit attribute element
-- CHECK-NEXT: 133..137 v(0) : std.standard.bit index
-- CHECK-NEXT: 133..134 v : std.standard.bit_vector
-- CHECK-NEXT: 135..136 0 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant v : bit_vector(0 to 3) := "0000";
  constant r : bit_vector := v'subtype(v);
  constant e : bit := v'element(v(0));
end;
