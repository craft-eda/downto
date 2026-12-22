-- A configuration as the root elaborates the entity it configures with the
-- architecture its block configuration names (LRM 3.4.1, 3.4.2, 14.2); the
-- root line names the configuration.
-- RUN: downto elab --top work.leaf_cfg t.vhd | FileCheck %s
-- CHECK: leaf: work.leaf(b) [configuration leaf_cfg]
-- CHECK-NEXT:   port d : in bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
configuration leaf_cfg of leaf is
  for b
  end for;
end configuration;
