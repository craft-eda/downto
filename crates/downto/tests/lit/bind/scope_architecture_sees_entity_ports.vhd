-- An architecture extends its entity's declarative region (LRM 12.1), so
-- ports and generics are directly visible; std.standard is implicitly used.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: 27..34 natural -> std.standard.natural@subtype
-- CHECK: 54..57 bit -> std.standard.bit@type
-- CHECK: 90..91 e -> work.e@entity
-- CHECK: 110..117 natural -> std.standard.natural@subtype
-- CHECK: 121..122 w -> work.e.w@generic
-- CHECK: 137..140 bit -> std.standard.bit@type
-- CHECK: 150..151 s -> work.e(a).s@signal
-- CHECK: 155..156 p -> work.e.p@port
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
