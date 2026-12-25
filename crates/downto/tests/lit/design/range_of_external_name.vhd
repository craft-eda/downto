-- A generate parameter has the base type of its range, also where an external
-- name gives a bound (DS-6, LRM 8.7, 11.8).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: constant n : type 0 = 2 at
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 0 = 1 at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 0 = 2 at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  constant n : natural := 2;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  g : for i in 1 to << constant u.n : natural >> generate
  end generate;
end architecture;
