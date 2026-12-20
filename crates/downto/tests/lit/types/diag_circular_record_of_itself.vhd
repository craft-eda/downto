-- A record element cannot be of the record type being declared: the name
-- is not yet visible as a type there.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.r : untyped (unresolved)
-- CHECK-NEXT: field work.p.r.next_r : untyped (unresolved)
-- CHECK-NEXT: t.vhd:45..46: error[DT0213]: r is used before its declaration
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type r is record
    next_r : r;
  end record;
end;
