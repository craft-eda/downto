-- The prefix and the index or range expressions of indexed and slice names
-- are names in their own right (LRM 8.4, 8.5).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 68..75 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 89..92 bit -> std.standard.bit@type
-- CHECK-NEXT: 107..110 arr -> work.e(a).arr@type
-- CHECK-NEXT: 133..136 arr -> work.e(a).arr@type
-- CHECK-NEXT: 159..162 bit -> std.standard.bit@type
-- CHECK-NEXT: 179..186 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 201..202 s -> work.e(a).s@signal
-- CHECK-NEXT: 206..207 v -> work.e(a).v@signal
-- CHECK-NEXT: 208..209 i -> work.e(a).i@constant
-- CHECK-NEXT: 214..215 w -> work.e(a).w@signal
-- CHECK-NEXT: 219..220 v -> work.e(a).v@signal
-- CHECK-NEXT: 221..222 i -> work.e(a).i@constant
-- CHECK-NEXT: 226..227 i -> work.e(a).i@constant
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type arr is array (natural range <>) of bit;
  signal v : arr(0 to 7);
  signal w : arr(0 to 1);
  signal s : bit;
  constant i : natural := 2;
begin
  s <= v(i);
  w <= v(i to i + 1);
end architecture;
