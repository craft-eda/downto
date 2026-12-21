-- The implicit WRITE of a file type declares its value parameter with the
-- type mark of the file type, here a fully constrained array subtype (LRM
-- 5.5.2), so an aggregate with others has an index range as its actual
-- (LRM 9.3.3.3 a); both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.t entity t.vhd
-- CHECK-NEXT: work.t(a) architecture t.vhd
-- CHECK-NEXT: 69..75 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 69..70 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 74..75 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 142..152 write_mode : std.standard.file_open_kind via std.standard.write_mode
-- CHECK-NEXT: 156..164 "f1.bin" : std.standard.string
-- CHECK-NEXT: 178..203 write(f, (others => '1')) : procedure via implicit write [work.t(a).ft, std.standard.bit_vector] of work.t(a).ft
-- CHECK-NEXT: 184..185 f : work.t(a).ft
-- CHECK-NEXT: 187..202 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 198..201 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity t is end;
architecture a of t is
  subtype word is bit_vector(0 to 3);
  type ft is file of word;
begin
  process
    file f : ft open write_mode is "f1.bin";
  begin
    write(f, (others => '1'));
    wait;
  end process;
end;
