-- The LENGTH form of READ is declared only for an array type mark (LRM
-- 5.5.2); a file of a record keeps the two-parameter READ. LRM 5.5.1
-- requires that record to be fully constrained: GHDL 6.1.0 reports the
-- file type below, NVC 1.23.1 accepts it with the two-parameter READ. The
-- type stage does not check this rule.
-- RUN: downto types --unit work.p t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.r : record (a)
-- CHECK-NEXT: implicit "=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: field work.p.r.a : std.standard.bit_vector
-- CHECK-NEXT: type work.p.rf : file of work.p.r
-- CHECK-NEXT: implicit file_open [work.p.rf, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.rf, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.rf]
-- CHECK-NEXT: implicit read [work.p.rf, work.p.r]
-- CHECK-NEXT: implicit write [work.p.rf, work.p.r]
-- CHECK-NEXT: implicit flush [work.p.rf]
-- CHECK-NEXT: implicit endfile [work.p.rf return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type r is record a : bit_vector; end record;
  type rf is file of r;
end;
