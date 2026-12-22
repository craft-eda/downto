-- Block configurations of a for generate statement whose generate
-- specifications overlap (LRM 3.4.2): each block takes the first one that
-- applies to its value, and a later one that applies to a value an
-- earlier one applies to is reported once, at the first such value in the
-- order of the generate, downwards for a descending range.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   g(5): for generate
-- CHECK-NEXT:     constant i : integer = 5
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:   g(4): for generate
-- CHECK-NEXT:     constant i : integer = 4
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:   g(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:   h(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:   h(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:   h(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:   h(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:   h(4): for generate
-- CHECK-NEXT:     constant i : integer = 4
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:   h(5): for generate
-- CHECK-NEXT:     constant i : integer = 5
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT: t.vhd:497..506: error[DT0448]: block g(3) has a block configuration before this one in the same block configuration (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:744..753: error[DT0448]: block h(3) has a block configuration before this one in the same block configuration (LRM 3.4.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
  end component;
begin
  g : for i in 5 downto 0 generate
    u : leaf;
  end generate;
  h : for i in 0 to 5 generate
    u : leaf;
  end generate;
end architecture;
configuration cfg of top is
  for rtl
    for g(1 to 3)
      for u : leaf use entity work.leaf(b); end for;
    end for;
    for g(2 to 5)
      for u : leaf use entity work.leaf(a); end for;
    end for;
    for g(0)
      for u : leaf use entity work.leaf(a); end for;
    end for;
    for h(3 to 4)
      for u : leaf use entity work.leaf(b); end for;
    end for;
    for h(2 to 5)
      for u : leaf use entity work.leaf(a); end for;
    end for;
    for h(0 to 1)
      for u : leaf use entity work.leaf(a); end for;
    end for;
  end for;
end configuration;
