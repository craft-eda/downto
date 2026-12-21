-- A parenthesized expression after a user-defined attribute indexes its
-- value (LRM 8.6); both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 64..70 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 64..65 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 69..70 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 163..175 (1, 2, 3, 4) : work.e(a).pins_t
-- CHECK-NEXT: 164..165 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 167..168 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 170..171 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 173..174 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 203..212 s'pins(2) : std.standard.integer attribute pins
-- CHECK-NEXT: 210..211 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 239..245 s'pins : work.e(a).pins_t attribute pins
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type pins_t is array (0 to 3) of natural;
  attribute pins : pins_t;
  signal s : bit;
  attribute pins of s : signal is (1, 2, 3, 4);
  constant k : natural := s'pins(2);
  constant j : pins_t := s'pins;
begin
end;
