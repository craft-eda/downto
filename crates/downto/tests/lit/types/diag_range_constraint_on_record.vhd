-- A range constraint needs a scalar type (LRM 5.2.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.r : record (a)
-- CHECK-NEXT: implicit "=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: field work.p.r.a : std.standard.integer
-- CHECK-NEXT: subtype work.p.t : work.p.r range 0 to 1
-- CHECK-NEXT: t.vhd:72..73: error[DT0309]: a range constraint needs a scalar type, and r is a record type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type r is record a : integer; end record;
  subtype t is r range 0 to 1;
end;
