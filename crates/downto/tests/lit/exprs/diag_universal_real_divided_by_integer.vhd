-- 1.0 / 2 is universal real and does not convert to REAL (LRM 9.3.6).
-- Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..43 1.0 / 2 : error
-- CHECK-NEXT: 36..39 1.0 : universal_real
-- CHECK-NEXT: 42..43 2 : universal_integer
-- CHECK-NEXT: t.vhd:36..43: error[DT0302]: expression of type universal_real where type real is required
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : real := 1.0 / 2;
end;
