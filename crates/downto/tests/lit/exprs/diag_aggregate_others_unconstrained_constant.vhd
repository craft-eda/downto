-- An aggregate with others as the value of a constant of an unconstrained
-- array subtype: its index range is not determined (LRM 9.3.3.3 f); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 42..57 (others => '0') : error
-- CHECK-NEXT: 53..56 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:42..57: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant z : bit_vector := (others => '0');
end;
