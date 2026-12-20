-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.pt : protected
-- CHECK-NEXT: procedure work.p.pt.inc : []
-- CHECK-NEXT: type work.p.arr : array (0 to 1 : std.standard.integer) of work.p.pt
-- CHECK-NEXT: implicit "=" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.arr, work.p.arr return work.p.arr]
-- CHECK-NEXT: implicit "&" [work.p.arr, work.p.pt return work.p.arr]
-- CHECK-NEXT: implicit "&" [work.p.pt, work.p.arr return work.p.arr]
-- CHECK-NEXT: implicit "&" [work.p.pt, work.p.pt return work.p.arr]
-- CHECK-NEXT: t.vhd:104..106: error[DT0308]: an element of a composite type cannot be of protected type pt
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pt is protected
    procedure inc;
  end protected;
  type arr is array (0 to 1) of pt;
end;
