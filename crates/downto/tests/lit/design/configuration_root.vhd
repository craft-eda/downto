-- A configuration declaration as the root gives the unit of the entity it
-- configures, with the architecture it names, and its own name (DS-2, LRM
-- 3.4, 14.2).
-- RUN: downto design --top work.top_cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(b) [configuration top_cfg]
-- CHECK-NEXT: unit 0: work.top(b)
-- FILE: t.vhd
entity top is
end entity;
architecture a of top is
begin
end architecture;
architecture b of top is
begin
end architecture;
configuration top_cfg of top is
  for b
  end for;
end configuration;
