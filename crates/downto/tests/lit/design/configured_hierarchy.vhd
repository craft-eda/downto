-- The blocks of a generate statement can be configured apart, which gives
-- their instances units of their own (DS-2, DS-6, LRM 3.4.2, 3.4.3).
-- RUN: downto design --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK: unit 0: work.leaf(first)
-- CHECK: unit 1: work.leaf(last)
-- CHECK: unit 2: work.top(rtl)
-- CHECK: type 0: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: block 1 lanes in 0: for generate, i : type 0 = 0 at
-- CHECK-NEXT: block 2 lanes in 0: for generate, i : type 0 = 1 at
-- CHECK-NEXT: instance u in block 1: unit 0 [component work.top(rtl).leaf] at
-- CHECK-NEXT: instance u in block 2: unit 1 [component work.top(rtl).leaf] at
-- FILE: t.vhd
entity leaf is
end entity;
architecture first of leaf is
begin
end architecture;
architecture last of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
  end component;
begin
  lanes : for i in 0 to 1 generate
    u : leaf;
  end generate;
end architecture;
configuration cfg of top is
  for rtl
    for lanes(0)
      for u : leaf use entity work.leaf(first);
      end for;
    end for;
    for lanes(1)
      for u : leaf use entity work.leaf(last);
      end for;
    end for;
  end for;
end configuration;
