-- For a file of an unbounded array type READ has an extra LENGTH out
-- parameter (LRM 5.5.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.text_file : file of std.standard.string
-- CHECK-NEXT: implicit file_open [work.p.text_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.text_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.text_file]
-- CHECK-NEXT: implicit read [work.p.text_file, std.standard.string]
-- CHECK-NEXT: implicit read [work.p.text_file, std.standard.string, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.text_file, std.standard.string]
-- CHECK-NEXT: implicit flush [work.p.text_file]
-- CHECK-NEXT: implicit endfile [work.p.text_file return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type text_file is file of string;
end;
