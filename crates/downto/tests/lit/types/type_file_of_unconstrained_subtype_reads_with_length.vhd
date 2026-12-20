-- A subtype without an index constraint of an unbounded array type, such
-- as STD_LOGIC_VECTOR, still denotes an unconstrained array.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.chars : std.standard.string
-- CHECK-NEXT: type work.p.slv_file : file of ieee.std_logic_1164.std_logic_vector (base ieee.std_logic_1164.std_ulogic_vector)
-- CHECK-NEXT: implicit file_open [work.p.slv_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.slv_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.slv_file]
-- CHECK-NEXT: implicit read [work.p.slv_file, ieee.std_logic_1164.std_ulogic_vector, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.slv_file, ieee.std_logic_1164.std_ulogic_vector]
-- CHECK-NEXT: implicit flush [work.p.slv_file]
-- CHECK-NEXT: implicit endfile [work.p.slv_file return std.standard.boolean]
-- CHECK-NEXT: type work.p.chars_file : file of work.p.chars (base std.standard.string)
-- CHECK-NEXT: implicit file_open [work.p.chars_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.chars_file, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.chars_file]
-- CHECK-NEXT: implicit read [work.p.chars_file, std.standard.string, std.standard.integer]
-- CHECK-NEXT: implicit write [work.p.chars_file, std.standard.string]
-- CHECK-NEXT: implicit flush [work.p.chars_file]
-- CHECK-NEXT: implicit endfile [work.p.chars_file return std.standard.boolean]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: procedure work.p(body).get : [work.p.slv_file, work.p.chars_file]
-- CHECK-NEXT: parameter work.p(body).get.f : work.p.slv_file
-- CHECK-NEXT: parameter work.p(body).get.g : work.p.chars_file
-- CHECK-NEXT: variable work.p(body).get.v : ieee.std_logic_1164.std_logic_vector(7 downto 0) (base ieee.std_logic_1164.std_ulogic_vector)
-- CHECK-NEXT: variable work.p(body).get.s : std.standard.string(1 to 4)
-- CHECK-NEXT: variable work.p(body).get.n : std.standard.natural (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  subtype chars is string;
  type slv_file is file of std_logic_vector;
  type chars_file is file of chars;
end;
package body p is
  procedure get(file f : slv_file; file g : chars_file) is
    variable v : std_logic_vector(7 downto 0);
    variable s : string(1 to 4);
    variable n : natural;
  begin
    read(f, v, n);
    read(g, s, n);
  end procedure;
end;
