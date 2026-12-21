-- 1.5 * (2 + 3): the sum is no literal and does not convert to REAL, and
-- no "*" takes universal real and universal integer to REAL (LRM 9.3.6).
-- Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..49 1.5 * (2 + 3) : error
-- CHECK-NEXT: 36..39 1.5 : universal_real
-- CHECK-NEXT: 42..49 (2 + 3) : universal_integer
-- CHECK-NEXT: 43..48 2 + 3 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 43..44 2 : universal_integer
-- CHECK-NEXT: 47..48 3 : universal_integer
-- CHECK-NEXT: t.vhd:36..49: error[DT0302]: expression of type universal_real where type real is required
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : real := 1.5 * (2 + 3);
end;
