-- Each case-generate alternative is its own declarative region (LRM 11.8, 12.1);
-- unlabelled alternatives still get distinct regions.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 integer -> std.standard.integer@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 72..73 e -> work.e@entity
-- CHECK-NEXT: 94..95 n -> work.e.n@generic
-- CHECK-NEXT: 142..145 bit -> std.standard.bit@type
-- CHECK-NEXT: 163..164 s -> work.e(a).g.zero.s@signal
-- CHECK-NEXT: 168..171 '1' -> overloaded(2)
-- CHECK-NEXT: 223..226 bit -> std.standard.bit@type
-- CHECK-NEXT: 244..245 t -> work.e(a).g.alternative#2.t@signal
-- CHECK-NEXT: 249..252 '0' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (n : integer := 0);
end entity;
architecture a of e is
begin
  g : case n generate
    when zero: 0 =>
      signal s : bit;
    begin
      s <= '1';
    end zero;
    when others =>
      signal t : bit;
    begin
      t <= '0';
  end generate;
end architecture;
