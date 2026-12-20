-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: procedure work.p.r : [std.standard.bit_vector]
-- CHECK-NEXT: parameter work.p.r.v : std.standard.bit_vector
-- CHECK-NEXT: subtype work.p.t : std.standard.bit
-- CHECK-NEXT: t.vhd:59..60: error[DT0218]: r denotes procedure r, not a resolution function
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure r(v : bit_vector);
  subtype t is r bit;
end;
