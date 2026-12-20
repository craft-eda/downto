-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.t : std.standard.bit_vector range 0 to 1
-- CHECK-NEXT: t.vhd:28..38: error[DT0309]: a range constraint needs a scalar type, and bit_vector is an array type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype t is bit_vector range 0 to 1;
end;
