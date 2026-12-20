-- A generate parameter hides an architecture signal inside the generate only
-- (LRM 11.8, 12.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 78..88 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 139..140 v -> work.e(a).v@signal
-- CHECK-NEXT: 141..142 i -> work.e(a).g.i@generate-parameter
-- CHECK-NEXT: 147..150 '0' -> overloaded(2)
-- CHECK-NEXT: 170..171 v -> work.e(a).v@signal
-- CHECK-NEXT: 178..179 i -> work.e(a).i@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal i : bit;
  signal v : bit_vector(0 to 1);
begin
  g : for i in 0 to 1 generate
    v(i) <= '0';
  end generate;
  v(0) <= i;
end architecture;
