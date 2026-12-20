-- A type cannot be used in its own definition.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.u : untyped (unresolved)
-- CHECK-NEXT: t.vhd:43..44: error[DT0213]: u is used before its declaration
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type u is array (0 to 1) of u;
end;
