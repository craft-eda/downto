-- Inner generate statements see the outer generate parameter, which hides an
-- architecture signal of the same name (LRM 11.8, 12.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..67 integer -> std.standard.integer@type
-- CHECK-NEXT: 107..110 bit -> std.standard.bit@type
-- CHECK-NEXT: 125..126 m -> work.e(a).m@type
-- CHECK-NEXT: 206..207 x -> work.e(a).x@signal
-- CHECK-NEXT: 208..209 i -> work.e(a).g1.i@generate-parameter
-- CHECK-NEXT: 211..212 j -> work.e(a).g1.g2.j@generate-parameter
-- CHECK-NEXT: 217..220 '1' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal i : integer;
  type m is array (0 to 1, 0 to 1) of bit;
  signal x : m;
begin
  g1 : for i in 0 to 1 generate
    g2 : for j in 0 to 1 generate
      x(i, j) <= '1';
    end generate;
  end generate;
end architecture;
