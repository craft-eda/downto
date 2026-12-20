-- An entity name is visible right after its identifier (LRM 12.3), so it can
-- prefix expanded names in its own port list.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 57..67 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 68..69 e -> work.e@entity
-- CHECK-NEXT: 70..71 w -> work.e.w@generic
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (w : natural := 4);
  port (x : in bit_vector(e.w - 1 downto 0));
end entity;
