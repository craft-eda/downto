-- A block header's generic and port maps associate the block's own
-- generics and ports (LRM 11.2).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 103..110 integer -> std.standard.integer@type
-- CHECK-NEXT: 130..131 g -> formal work.e(a).b.g@generic
-- CHECK-NEXT: 156..159 bit -> std.standard.bit@type
-- CHECK-NEXT: 176..177 q -> formal work.e(a).b.q@port
-- CHECK-NEXT: 181..182 s -> work.e(a).s@signal
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  b : block is
    generic (g : integer);
    generic map (g => 1);
    port (q : in bit);
    port map (q => s);
  begin
  end block;
end architecture;
