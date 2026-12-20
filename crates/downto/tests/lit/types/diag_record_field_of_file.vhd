-- A record element cannot be of a file or protected type (LRM 5.3.3).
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
-- CHECK-NEXT: type work.p.r : record (h)
-- CHECK-NEXT: implicit "=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.r, work.p.r return std.standard.boolean]
-- CHECK-NEXT: field work.p.r.h : work.p.f
-- CHECK-NEXT: t.vhd:65..66: error[DT0308]: an element of a composite type cannot be of file type f
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type f is file of integer;
  type r is record h : f; end record;
end;
