-- For a file type whose type mark denotes an unconstrained or partially
-- constrained array type, READ is declared with a LENGTH out parameter in
-- place of the two-parameter form (LRM 5.5.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.text_file : file of std.standard.string
-- CHECK-NEXT: implicit file_open [work.p.text_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.text_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.text_file]
-- CHECK-NEXT: implicit read [work.p.text_file, std.standard.string, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.text_file, std.standard.string]
-- CHECK-NEXT: implicit flush [work.p.text_file]
-- CHECK-NEXT: implicit endfile [work.p.text_file return std.standard.boolean]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: procedure work.p(body).get : [work.p.text_file]
-- CHECK-NEXT: parameter work.p(body).get.f : work.p.text_file
-- CHECK-NEXT: variable work.p(body).get.s : std.standard.string(1 to 8)
-- CHECK-NEXT: variable work.p(body).get.n : std.standard.natural (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type text_file is file of string;
end;
package body p is
  procedure get(file f : text_file) is
    variable s : string(1 to 8);
    variable n : natural;
  begin
    read(f, s, n);
  end procedure;
end;
