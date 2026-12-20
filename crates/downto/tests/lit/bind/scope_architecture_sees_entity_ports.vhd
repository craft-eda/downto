-- An architecture extends its entity's declarative region (LRM 12.1), so
-- ports and generics are directly visible; std.standard is implicitly used.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 54..57 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 90..91 e -> work.e@entity
-- CHECK-NEXT: 108..111 bit -> std.standard.bit@type
-- CHECK-NEXT: 115..116 w -> work.e.w@generic
-- CHECK-NEXT: 126..127 s -> work.e(a).s@signal
-- CHECK-NEXT: 131..132 p -> work.e.p@port
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (w : natural := 1);
  port (p : bit);
end entity;
architecture a of e is
  signal s : bit := w;
begin
  s <= p;
end architecture;
