-- Earlier interface declarations are visible to later ones and to the port
-- list (LRM 6.5.6, 12.3), since visibility starts at the end of each declaration.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 32..39 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 54..61 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 65..66 w -> work.e.w@generic
-- CHECK-NEXT: 85..95 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 96..97 d -> work.e.d@generic
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (
    w : natural := 8;
    d : natural := w * 2);
  port (x : bit_vector(d - 1 downto 0));
end entity;
