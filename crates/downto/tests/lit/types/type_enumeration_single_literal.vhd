-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.unit_t : enumeration (only)
-- CHECK-NEXT: implicit "=" [work.p.unit_t, work.p.unit_t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.unit_t, work.p.unit_t return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.unit_t, work.p.unit_t return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.unit_t, work.p.unit_t return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.unit_t, work.p.unit_t return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.unit_t, work.p.unit_t return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.unit_t, work.p.unit_t return work.p.unit_t]
-- CHECK-NEXT: implicit maximum [work.p.unit_t, work.p.unit_t return work.p.unit_t]
-- CHECK-NEXT: implicit to_string [work.p.unit_t return std.standard.string]
-- CHECK-NEXT: literal work.p.only : work.p.unit_t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type unit_t is (only);
end;
