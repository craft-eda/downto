-- 1 + 2 = 3 has an interpretation without any conversion, the universal
-- "=" and "+", so it is chosen (LRM 9.3.6). Both reference tools accept
-- it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..48 1 + 2 = 3 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 39..44 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 39..40 1 : universal_integer
-- CHECK-NEXT: 43..44 2 : universal_integer
-- CHECK-NEXT: 47..48 3 : universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : boolean := 1 + 2 = 3;
end;
