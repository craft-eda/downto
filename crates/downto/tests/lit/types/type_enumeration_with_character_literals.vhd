-- Character literals are enumeration literals too (LRM 5.2.2.1); a type
-- with both kinds of literal still gets the ordinary enumeration operations.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.mixed : enumeration ('0', '1', z, 'X')
-- CHECK-NEXT: implicit "=" [work.p.mixed, work.p.mixed return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.mixed, work.p.mixed return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.mixed, work.p.mixed return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.mixed, work.p.mixed return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.mixed, work.p.mixed return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.mixed, work.p.mixed return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.mixed, work.p.mixed return work.p.mixed]
-- CHECK-NEXT: implicit maximum [work.p.mixed, work.p.mixed return work.p.mixed]
-- CHECK-NEXT: implicit to_string [work.p.mixed return std.standard.string]
-- CHECK-NEXT: literal work.p.'0' : work.p.mixed
-- CHECK-NEXT: literal work.p.'1' : work.p.mixed
-- CHECK-NEXT: literal work.p.z : work.p.mixed
-- CHECK-NEXT: literal work.p.'X' : work.p.mixed
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mixed is ('0', '1', z, 'X');
end;
