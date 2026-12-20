-- A fully constrained array subtype gets the two-parameter READ.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.word : std.standard.bit_vector(7 downto 0)
-- CHECK-NEXT: type work.p.word_file : file of work.p.word (base std.standard.bit_vector)
-- CHECK-NEXT: implicit file_open [work.p.word_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.word_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.word_file]
-- CHECK-NEXT: implicit read [work.p.word_file, std.standard.bit_vector]
-- CHECK-NEXT: implicit write [work.p.word_file, std.standard.bit_vector]
-- CHECK-NEXT: implicit flush [work.p.word_file]
-- CHECK-NEXT: implicit endfile [work.p.word_file return std.standard.boolean]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: procedure work.p(body).get : [work.p.word_file]
-- CHECK-NEXT: parameter work.p(body).get.f : work.p.word_file
-- CHECK-NEXT: variable work.p(body).get.w : work.p.word (base std.standard.bit_vector)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype word is bit_vector(7 downto 0);
  type word_file is file of word;
end;
package body p is
  procedure get(file f : word_file) is
    variable w : word;
  begin
    read(f, w);
  end procedure;
end;
