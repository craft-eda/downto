-- A choice that is not locally static is allowed as the single choice of
-- the single association (LRM 9.3.3.3). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 43..49 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 43..44 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 48..49 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 97..100 sel : std.standard.integer
-- CHECK-NEXT: 130..136 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 130..131 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 135..136 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 151..152 v : std.standard.bit_vector
-- CHECK-NEXT: 156..171 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 167..170 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 177..178 v : std.standard.bit_vector
-- CHECK-NEXT: 182..194 (sel => '1') : std.standard.bit_vector
-- CHECK-NEXT: 183..186 sel : std.standard.integer
-- CHECK-NEXT: 190..193 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 200..201 v : std.standard.bit_vector
-- CHECK-NEXT: 205..230 (1 => '1', others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 206..207 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 211..214 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 226..229 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (sel : in natural range 0 to 3);
end;
architecture a of e is
begin
  process (sel)
    variable v : bit_vector(0 to 3);
  begin
    v := (others => '0');
    v := (sel => '1');
    v := (1 => '1', others => '0');
  end process;
end;
