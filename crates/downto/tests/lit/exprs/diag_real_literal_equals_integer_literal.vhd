-- 1.0 = 1 has no "=" of universal real and universal integer, and neither
-- literal converts to the other's type (LRM 9.3.6). Both reference tools
-- reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..46 1.0 = 1 : error
-- CHECK-NEXT: 39..42 1.0 : universal_real
-- CHECK-NEXT: 45..46 1 : universal_integer
-- CHECK-NEXT: t.vhd:39..46: error[DT0315]: no visible operator "=" accepts universal_real, universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : boolean := 1.0 = 1;
end;
