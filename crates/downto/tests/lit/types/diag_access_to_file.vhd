-- An access type cannot designate a file type (LRM 5.4.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.f : file of std.standard.integer
-- CHECK-NEXT: implicit file_open [work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.f]
-- CHECK-NEXT: implicit read [work.p.f, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.f, std.standard.integer]
-- CHECK-NEXT: implicit flush [work.p.f]
-- CHECK-NEXT: implicit endfile [work.p.f return std.standard.boolean]
-- CHECK-NEXT: type work.p.f_ptr : access work.p.f
-- CHECK-NEXT: implicit "=" [work.p.f_ptr, work.p.f_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.f_ptr, work.p.f_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.f_ptr]
-- CHECK-NEXT: t.vhd:65..66: error[DT0308]: an access type cannot designate file type f
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type f is file of integer;
  type f_ptr is access f;
end;
