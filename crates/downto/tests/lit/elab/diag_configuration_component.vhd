-- Component configurations (LRM 3.4.3, 7.3.2.1): two for one instance
-- (DT0448); a binding indication without an entity aspect for an instance
-- no configuration specification binds, an incremental one whose entity
-- aspect differs from that of the primary binding indication, or one for an
-- instance bound to open (DT0455); an incremental port map for a port the
-- primary binding associates (DT0456). `others` names the instances neither
-- a configuration specification nor an earlier component configuration
-- names.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u0: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port e : in bit
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT:   u3: not elaborated
-- CHECK-NEXT:   u4: not elaborated
-- CHECK-NEXT:   u5: not elaborated
-- CHECK-NEXT:   u6: not elaborated
-- CHECK-NEXT:   u7: work.leaf(b) [component leaf]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port e : in bit
-- CHECK-NEXT: t.vhd:1057..1066: error[DT0448]: this component configuration applies to instance u0 of component leaf, which a component configuration before it in the same block configuration configures already (LRM 3.4.2, 3.4.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:1119..1128: error[DT0456]: the port map of this component configuration associates port d of the bound entity, which the configuration specification that binds instance u1 of component leaf associates already (LRM 7.3.2.1) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:1183..1192: error[DT0455]: the entity aspect of this component configuration is entity work.leaf(b), but the configuration specification that binds instance u2 of component leaf has entity work.leaf(a); an incremental binding indication names the same entity and architecture, or the same configuration (LRM 7.3.2.1) (in instance :top:u2)
-- CHECK-NEXT: t.vhd:1266..1275: error[DT0455]: a configuration specification binds instance u3 of component leaf to open, so the binding indication of this component configuration cannot bind it incrementally (LRM 7.3.2.1) (in instance :top:u3)
-- CHECK-NEXT: t.vhd:1325..1334: error[DT0455]: the binding indication of this component configuration has no entity aspect, and no configuration specification binds instance u4 of component leaf (LRM 7.3.2.1) (in instance :top:u4)
-- CHECK-NEXT: t.vhd:1384..1393: error[DT0455]: the entity aspect of this component configuration is entity work.leaf(a), but the configuration specification that binds instance u5 of component leaf has entity work.leaf; an incremental binding indication names the same entity and architecture, or the same configuration (LRM 7.3.2.1) (in instance :top:u5)
-- CHECK-NEXT: t.vhd:1467..1476: error[DT0455]: the entity aspect of this component configuration is entity work.leaf(a), but the configuration specification that binds instance u6 of component leaf has configuration work.leaf_cfg; an incremental binding indication names the same entity and architecture, or the same configuration (LRM 7.3.2.1) (in instance :top:u6)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1);
  port (d : in bit; e : in bit := '0');
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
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
    port (d : in bit; e : in bit := '0');
  end component;
  signal s : bit;
  for u1 : leaf use entity work.leaf(a) port map (d => d, e => open);
  for u2 : leaf use entity work.leaf(a);
  for u3 : leaf use open;
  for u5 : leaf use entity work.leaf;
  for u6 : leaf use configuration work.leaf_cfg;
begin
  u0 : leaf port map (d => s);
  u1 : leaf port map (d => s);
  u2 : leaf port map (d => s);
  u3 : leaf port map (d => s);
  u4 : leaf port map (d => s);
  u5 : leaf port map (d => s);
  u6 : leaf port map (d => s);
  u7 : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for u0 : leaf
      use entity work.leaf(a);
    end for;
    for u0 : leaf
      use entity work.leaf(b);
    end for;
    for u1 : leaf
      port map (d => d, e => e);
    end for;
    for u2 : leaf
      use entity work.leaf(b) generic map (w => w);
    end for;
    for u3 : leaf
      generic map (w => w);
    end for;
    for u4 : leaf
      generic map (w => w);
    end for;
    for u5 : leaf
      use entity work.leaf(a) generic map (w => w);
    end for;
    for u6 : leaf
      use entity work.leaf(a) generic map (w => w);
    end for;
    for others : leaf
      use entity work.leaf(b);
    end for;
  end for;
end configuration;
