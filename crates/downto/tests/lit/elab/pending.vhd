-- Constructs of later slices are listed as pending, without a diagnostic:
-- component instances, whether or not the reserved word component appears
-- and with no maps, a configuration instance, a block statement, for, if
-- and case generate statements, and the processes and statements
-- equivalent to processes (LRM 14.5.5), the entity's passive statements
-- among them.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   c0: pending component
-- CHECK-NEXT:   c1: pending component
-- CHECK-NEXT:   c2: pending component
-- CHECK-NEXT:   f0: pending configuration
-- CHECK-NEXT:   b0: pending block
-- CHECK-NEXT:   g0: pending generate
-- CHECK-NEXT:   g1: pending generate
-- CHECK-NEXT:   g2: pending generate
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
