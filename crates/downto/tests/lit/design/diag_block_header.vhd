-- What the maps of a block statement do not give the block cites the error in
-- the map, also in a block within it (DS-6, DS-12, LRM 11.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 2 to 4) of type 2
-- CHECK-NEXT: unknown 0: the value of generic w: error, DT0400 at t.vhd:{{[0-9.]+}}: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:b)
-- CHECK-NEXT: unknown 1: the subtype of signal s: error, DT0400 at t.vhd:{{[0-9.]+}}: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:b)
-- CHECK-NEXT: unknown 2: the value of constant c: error, DT0400 at t.vhd:{{[0-9.]+}}: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:b)
-- CHECK-NEXT: block 1 b in 0: block at
-- CHECK-NEXT: generic w : type 0 = unknown 0 at
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: signal s : unknown 1, unresolved at
-- CHECK-NEXT: signal t : type 3, unresolved at
-- CHECK-NEXT: block 2 inner in 1: block at
-- CHECK-NEXT: constant c : type 1 = unknown 2 at
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  b : block is
    generic (
      w : positive;
      n : positive := 2);
    generic map (
      w => 0);
    signal s : bit_vector(w to 4);
    signal t : bit_vector(n to 4);
  begin
    inner : block is
      constant c : natural := w;
    begin
    end block;
  end block;
end architecture;
