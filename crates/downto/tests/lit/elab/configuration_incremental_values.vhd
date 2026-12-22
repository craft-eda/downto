-- The generic map of an incremental binding indication associates the
-- generics of the entity of the primary binding, named by a configuration
-- specification as an entity or through a configuration (LRM 7.3.2.1):
-- its actuals have the types of those generics and are evaluated in the
-- configuration declaration, and each value replaces the one the primary
-- binding gives.
-- RUN: downto elab --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 5
-- CHECK-NEXT:     generic t : time = 2000000 fs
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   u2: work.leaf(a) [component leaf] [configuration leaf_cfg]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     generic t : time = 4000000 fs
-- CHECK-NEXT:     port d : in bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1; t : time := 1 ns);
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
configuration leaf_cfg of leaf is
  for a
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : positive := 2);
    port (d : in bit);
  end component;
  signal s : bit;
  for u1 : leaf use entity work.leaf(a) generic map (w => 2);
  for u2 : leaf use configuration work.leaf_cfg;
begin
  u1 : leaf port map (d => s);
  u2 : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for u1 : leaf
      generic map (w => 5, t => 2 ns);
    end for;
    for u2 : leaf
      generic map (t => 3 ns + 1 ns);
    end for;
  end for;
end configuration;
