-- A file type cannot hold access, file or protected values, nor
-- multidimensional arrays (LRM 5.5.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.ip]
-- CHECK-NEXT: type work.p.f : file of work.p.ip
-- CHECK-NEXT: implicit file_open [work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.f]
-- CHECK-NEXT: implicit read [work.p.f, work.p.ip]
-- CHECK-NEXT: implicit write [work.p.f, work.p.ip]
-- CHECK-NEXT: implicit flush [work.p.f]
-- CHECK-NEXT: implicit endfile [work.p.f return std.standard.boolean]
-- CHECK-NEXT: t.vhd:62..64: error[DT0308]: a file type cannot hold values of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
  type f is file of ip;
end;
