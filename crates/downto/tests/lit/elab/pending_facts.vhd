-- In the fact form, each pending construct is a pending PATH KIND line.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top s -
-- CHECK-NEXT: generic :top n 2
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: pending :top:b0 block
-- CHECK-NEXT: pending :top:c0 component
-- CHECK-NEXT: pending :top:c1 component
-- CHECK-NEXT: pending :top:c2 component
-- CHECK-NEXT: pending :top:f0 configuration
-- CHECK-NEXT: pending :top:g0 generate
-- CHECK-NEXT: pending :top:g1 generate
-- CHECK-NEXT: pending :top:g2 generate
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: signal :top s
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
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
  generic (n : natural := 2);
begin
  check : assert n > 0;
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  component empty is
  end component;
  signal s : bit;
  procedure tick is begin end procedure;
begin
  c0 : leaf port map (d => s);
  c1 : component leaf port map (d => s);
  c2 : empty;
  f0 : configuration work.leaf_cfg port map (d => s);
  b0 : block is
    signal inner : bit;
  begin
  end block;
  g0 : for i in 0 to n - 1 generate
    u : entity work.leaf port map (d => s);
  end generate;
  g1 : if n > 1 generate
  end generate;
  g2 : case n generate
    when 2 => 
    when others =>
  end generate;
  p0 : process begin wait; end process;
  s <= '0';
  a0 : assert s = '0';
  t0 : tick;
end architecture;
