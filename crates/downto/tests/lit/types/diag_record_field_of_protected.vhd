-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.pt : protected
-- CHECK-NEXT: procedure work.p.pt.inc : []
-- CHECK-NEXT: type work.p.r : record (h)
-- CHECK-NEXT: implicit "=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: field work.p.r.h : work.p.pt
-- CHECK-NEXT: t.vhd:95..97: error[DT0308]: an element of a composite type cannot be of protected type pt
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pt is protected
    procedure inc;
  end protected;
  type r is record h : pt; end record;
end;
