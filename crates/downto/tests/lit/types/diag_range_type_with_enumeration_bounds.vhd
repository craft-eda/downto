-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t : untyped (bounds)
-- CHECK-NEXT: t.vhd:31..34: error[DT0312]: the bounds of a range type definition must be of an integer or floating type, not character
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is range 'a' to 'z';
end;
