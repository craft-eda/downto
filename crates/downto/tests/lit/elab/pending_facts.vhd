-- In the fact form, each pending construct is a pending PATH KIND line.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top s -
-- CHECK-NEXT: generic :top n 2
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: pending :top:f0 configuration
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
  signal s : bit;
begin
  f0 : configuration work.leaf_cfg port map (d => s);
  p0 : process begin wait; end process;
end architecture;
