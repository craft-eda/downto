-- A choice naming a port is not locally static (LRM 9.4.2), so it is
-- allowed only alone (LRM 9.3.3.3); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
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
-- CHECK-NEXT: 156..183 (sel => '1', others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 157..160 sel : error
-- CHECK-NEXT: 164..167 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 179..182 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:157..160: error[DT0319]: a choice that is not locally static, as the port sel, is allowed only as the single choice of an array aggregate with one element association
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
    v := (sel => '1', others => '0');
  end process;
end;
