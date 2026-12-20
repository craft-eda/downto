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
-- CHECK-NEXT: constant work.p.c : work.p.f
-- CHECK-NEXT: t.vhd:57..58: error[DT0311]: a constant cannot be of file type f
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type f is file of integer;
  constant c : f;
end;
