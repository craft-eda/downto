-- Each if-generate alternative is its own declarative region (LRM 11.8, 12.1),
-- so the same name may be declared in both and each use binds locally.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 integer -> std.standard.integer@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 72..73 e -> work.e@entity
-- CHECK-NEXT: 97..98 n -> work.e.n@generic
-- CHECK-NEXT: 127..130 bit -> std.standard.bit@type
-- CHECK-NEXT: 144..145 s -> work.e(a).g.one.s@signal
-- CHECK-NEXT: 149..152 '1' -> overloaded(2)
-- CHECK-NEXT: 178..179 n -> work.e.n@generic
-- CHECK-NEXT: 208..211 bit -> std.standard.bit@type
-- CHECK-NEXT: 225..226 s -> work.e(a).g.two.s@signal
-- CHECK-NEXT: 230..233 '0' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (n : integer := 0);
end entity;
architecture a of e is
begin
  g : if one: n = 1 generate
    signal s : bit;
  begin
    s <= '1';
  end one;
  elsif two: n = 2 generate
    signal s : bit;
  begin
    s <= '0';
  end two;
  else other: generate
  end other;
  end generate;
end architecture;
