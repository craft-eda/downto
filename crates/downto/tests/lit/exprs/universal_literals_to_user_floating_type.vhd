-- Literal operands convert to a user floating type through its own "*"
-- (LRM 9.3.6). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 37..49 0.0 to 100.0 : universal_real range
-- CHECK-NEXT: 37..40 0.0 : universal_real
-- CHECK-NEXT: 44..49 100.0 : universal_real
-- CHECK-NEXT: 77..86 1.0 * 2.0 : work.p.my_real via implicit "*" [work.p.my_real, work.p.my_real] of work.p.my_real
-- CHECK-NEXT: 77..80 1.0 : work.p.my_real (from universal_real)
-- CHECK-NEXT: 83..86 2.0 : work.p.my_real (from universal_real)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_real is range 0.0 to 100.0;
  constant c : my_real := 1.0 * 2.0;
end;
