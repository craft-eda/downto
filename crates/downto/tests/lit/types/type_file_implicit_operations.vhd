-- A file type gets FILE_OPEN in two forms, FILE_CLOSE, READ, WRITE, FLUSH
-- and ENDFILE (LRM 5.5.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.ints : file of std.standard.integer
-- CHECK-NEXT: implicit file_open [work.p.ints, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.ints, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.ints]
-- CHECK-NEXT: implicit read [work.p.ints, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.ints, std.standard.integer]
-- CHECK-NEXT: implicit flush [work.p.ints]
-- CHECK-NEXT: implicit endfile [work.p.ints return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ints is file of integer;
end;
