-- A partially constrained array subtype is not fully constrained either.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.words : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.bit_vector
-- CHECK-NEXT: implicit "=" [work.p.words, work.p.words return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.words, work.p.words return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.words, work.p.words return work.p.words]
-- CHECK-NEXT: implicit "&" [work.p.words, std.standard.bit_vector return work.p.words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, work.p.words return work.p.words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, std.standard.bit_vector return work.p.words]
-- CHECK-NEXT: subtype work.p.bytes : work.p.words(open)(7 downto 0)
-- CHECK-NEXT: type work.p.bytes_file : file of work.p.bytes (base work.p.words)
-- CHECK-NEXT: implicit file_open [work.p.bytes_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.bytes_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.bytes_file]
-- CHECK-NEXT: implicit read [work.p.bytes_file, work.p.words, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.bytes_file, work.p.words]
-- CHECK-NEXT: implicit flush [work.p.bytes_file]
-- CHECK-NEXT: implicit endfile [work.p.bytes_file return std.standard.boolean]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: procedure work.p(body).get : [work.p.bytes_file]
-- CHECK-NEXT: parameter work.p(body).get.f : work.p.bytes_file
-- CHECK-NEXT: variable work.p(body).get.b : work.p.bytes(0 to 3) (base work.p.words)
-- CHECK-NEXT: variable work.p(body).get.n : std.standard.natural (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  subtype bytes is words(open)(7 downto 0);
  type bytes_file is file of bytes;
end;
package body p is
  procedure get(file f : bytes_file) is
    variable b : bytes(0 to 3);
    variable n : natural;
  begin
    read(f, b, n);
  end procedure;
end;
