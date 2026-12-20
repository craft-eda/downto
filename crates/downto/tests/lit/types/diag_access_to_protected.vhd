-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.pt : protected
-- CHECK-NEXT: procedure work.p.pt.inc : []
-- CHECK-NEXT: type work.p.pt_ptr : access work.p.pt
-- CHECK-NEXT: implicit "=" [work.p.pt_ptr, work.p.pt_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.pt_ptr, work.p.pt_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.pt_ptr]
-- CHECK-NEXT: t.vhd:96..98: error[DT0308]: an access type cannot designate protected type pt
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pt is protected
    procedure inc;
  end protected;
  type pt_ptr is access pt;
end;
