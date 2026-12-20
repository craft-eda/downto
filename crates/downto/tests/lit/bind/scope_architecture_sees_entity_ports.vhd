-- An architecture extends its entity's declarative region (LRM 12.1), so
-- ports and generics are directly visible; std.standard is implicitly used.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 54..57 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 90..91 e -> work.e@entity
-- CHECK-NEXT: 110..117 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 121..122 w -> work.e.w@generic
-- CHECK-NEXT: 137..140 bit -> std.standard.bit@type
-- CHECK-NEXT: 150..151 s -> work.e(a).s@signal
-- CHECK-NEXT: 155..156 p -> work.e.p@port
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (w : natural := 1);
  port (p : bit);
end entity;
architecture a of e is
  constant k : natural := w;
  signal s : bit;
begin
  s <= p;
end architecture;
