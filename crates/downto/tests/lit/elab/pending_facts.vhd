-- In the fact form, each pending construct is a pending PATH KIND line.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top s -
-- CHECK-NEXT: bounds :top:f0 d -
-- CHECK-NEXT: generic :top n 2
-- CHECK-NEXT: generic :top sel "0110"
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: instance :top:f0 leaf(a)
-- CHECK-NEXT: pending :top:c generate
-- CHECK-NEXT: port :top:f0 d in
-- CHECK-NEXT: process :top:check
-- CHECK-NEXT: process :top:p0
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:f0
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
  generic (n : natural := 2; sel : bit_vector(3 downto 0) := "0110");
begin
  check : assert n > 0;
end entity;
architecture rtl of top is
  signal s : bit;
  alias al : bit_vector(1 downto 0) is sel(1 downto 0);
begin
  c : case al generate
    when "00" | "01" =>
    when "10" | "11" =>
  end generate;
  f0 : configuration work.leaf_cfg port map (d => s);
  p0 : process begin wait; end process;
end architecture;
