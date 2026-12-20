-- An enumeration literal and a parameterless function of the same result
-- type imported from two packages are homographs and both stay visible
-- (LRM 12.4 c).
-- RUN: downto types --unit work.r --overloads a t.vhd | FileCheck %s
-- CHECK: work.r package t.vhd
-- CHECK-NEXT: overloads a
-- CHECK-NEXT: visible work.p.a [return work.t.e]
-- CHECK-NEXT: visible work.t.a [return work.t.e]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package t is
  type e is (a, b);
end;
use work.t.all;
package p is
  function a return e;
end;
use work.t.all, work.p.all;
package r is
end;
