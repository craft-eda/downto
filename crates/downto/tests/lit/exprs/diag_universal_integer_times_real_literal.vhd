-- 2 * 1.0 is universal real; it does not convert to REAL, and 2 does not
-- convert to REAL (LRM 9.3.6). Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..43 2 * 1.0 : error
-- CHECK-NEXT: 36..37 2 : universal_integer
-- CHECK-NEXT: 40..43 1.0 : universal_real
-- CHECK-NEXT: t.vhd:36..43: error[DT0302]: expression of type universal_real where type real is required
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : real := 2 * 1.0;
end;
