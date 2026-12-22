-- Constructs of later slices are listed as pending, without a diagnostic:
-- the processes and the statements equivalent to processes (LRM 14.5.5),
-- the entity's passive statements among them.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   f0: work.leaf(a) [configuration leaf_cfg]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   processes: 5 pending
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
  procedure tick is begin end procedure;
begin
  f0 : configuration work.leaf_cfg port map (d => s);
  p0 : process begin wait; end process;
  s <= '0';
  a0 : assert s = '0';
  t0 : tick;
end architecture;
