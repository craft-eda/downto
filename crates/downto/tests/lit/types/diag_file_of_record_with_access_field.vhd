-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.ip]
-- CHECK-NEXT: type work.p.r : record (v)
-- CHECK-NEXT: implicit "=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: field work.p.r.v : work.p.ip
-- CHECK-NEXT: type work.p.f : file of work.p.r
-- CHECK-NEXT: implicit file_open [work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.f]
-- CHECK-NEXT: implicit read [work.p.f, work.p.r]
-- CHECK-NEXT: implicit write [work.p.f, work.p.r]
-- CHECK-NEXT: implicit flush [work.p.f]
-- CHECK-NEXT: implicit endfile [work.p.f return std.standard.boolean]
-- CHECK-NEXT: t.vhd:101..102: error[DT0308]: a file type cannot hold values of type r, which has an access subelement
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
  type r is record v : ip; end record;
  type f is file of r;
end;
