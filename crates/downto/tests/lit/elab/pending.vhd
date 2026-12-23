-- The processes and the statements equivalent to processes (LRM 14.5.5),
-- the entity's passive statements among them, each elaborated as a
-- process under its label or its implicit label (19.4.2.3), which counts
-- on from the entity's statements into the architecture's.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   f0: work.leaf(a) [configuration leaf_cfg]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   check: assertion
-- CHECK-NEXT:   p0: process
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:     drives s
-- CHECK-NEXT:   a0: assertion
-- CHECK-NEXT:     sensitivity s
-- CHECK-NEXT:   t0: call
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
