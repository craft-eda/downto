-- A map of a binding indication, of a configuration specification or of a
-- component configuration, that names a formal the bound entity does not
-- have is reported once, by name resolution (LRM 6.5.7.1, 7.3.2.2): the
-- instance is not elaborated, so the formals the map would have associated
-- are not reported again as left without an actual.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT: t.vhd:279..280: error[DT0219]: q is not a formal of entity work.leaf
-- CHECK-NEXT: t.vhd:470..471: error[DT0219]: q is not a formal of entity work.leaf
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  signal s : bit;
  for u1 : leaf use entity work.leaf(a) port map (q => d);
begin
  u1 : leaf port map (d => s);
  u2 : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for u2 : leaf
      use entity work.leaf(a) port map (q => d);
    end for;
  end for;
end configuration;
