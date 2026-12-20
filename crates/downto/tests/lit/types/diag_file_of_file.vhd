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
-- CHECK-NEXT: type work.p.ff : file of work.p.f
-- CHECK-NEXT: implicit file_open [work.p.ff, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.ff, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.ff]
-- CHECK-NEXT: implicit read [work.p.ff, work.p.f]
-- CHECK-NEXT: implicit write [work.p.ff, work.p.f]
-- CHECK-NEXT: implicit flush [work.p.ff]
-- CHECK-NEXT: implicit endfile [work.p.ff return std.standard.boolean]
-- CHECK-NEXT: t.vhd:63..64: error[DT0308]: a file type cannot hold values of file type f
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type f is file of integer;
  type ff is file of f;
end;
