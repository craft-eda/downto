-- Under --arch=last a binding without an architecture takes the one
-- analysed last (LRM 7.3.3), which a block configuration in the component
-- configuration must name (DT0457, LRM 3.4.2).
-- RUN: not downto elab --arch=last --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u0: not elaborated
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT:   u3: not elaborated
-- CHECK-NEXT:   u4: unbound [component leaf]
-- CHECK-NEXT:   u5: not elaborated
-- CHECK-NEXT:   n0: unbound [component nothing]
-- CHECK-NEXT: t.vhd:807..820: error[DT0457]: this component configuration holds a block configuration, so it binds all its instances to one design entity, but instance u1 of component leaf is bound to entity work.other and an instance before it to entity work.leaf (LRM 3.4.3) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:831..832: error[DT0457]: this block configuration names architecture a, but the instances are bound to architecture b of entity work.leaf (LRM 3.4.2) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:920..921: error[DT0457]: this block configuration names architecture a, but the instances are bound to architecture b of entity work.leaf (LRM 3.4.2) (in instance :top:u2)
-- CHECK-NEXT: t.vhd:958..967: error[DT0457]: instance u3 of component leaf is bound through a configuration, so it is not fully bound, as the block configuration of this component configuration requires (LRM 3.4.2, 7.3.2.2) (in instance :top:u3)
-- CHECK-NEXT: t.vhd:1018..1019: error[DT0206]: no architecture x of the bound entity
-- CHECK-NEXT: t.vhd:1056..1065: error[DT0457]: instance u4 of component leaf is bound to open, so it is not fully bound, as the block configuration of this component configuration requires (LRM 3.4.2, 7.3.2.2) (in instance :top:u4)
-- CHECK-NEXT: t.vhd:1092..1093: error[DT0206]: no architecture a of the bound entity
-- CHECK-NEXT: t.vhd:1150..1151: error[DT0457]: this block configuration names architecture a, but the instances are bound to architecture b of entity work.leaf (LRM 3.4.2) (in instance :top:u5)
-- CHECK-NEXT: t.vhd:1188..1200: error[DT0457]: no entity declaration named nothing is visible, so the default binding of instance n0 is open and it is not fully bound, as the block configuration of this component configuration requires (LRM 3.4.2, 7.3.3) (in instance :top:n0)
-- CHECK-NEXT: t.vhd:1211..1212: error[DT0206]: no architecture a of the bound entity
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
entity other is
  port (d : in bit);
end entity;
architecture x of other is
begin
end architecture;
configuration other_cfg of other is
  for x
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  component nothing is
  end component;
  signal s : bit;
  for u1 : leaf use entity work.other(x);
begin
  u0 : leaf port map (d => s);
  u1 : leaf port map (d => s);
  u2 : leaf port map (d => s);
  u3 : leaf port map (d => s);
  u4 : leaf port map (d => s);
  u5 : leaf port map (d => s);
  n0 : nothing;
end architecture;
configuration cfg of top is
  for rtl
    for u0, u1 : leaf
      for a
      end for;
    end for;
    for u2 : leaf
      use entity work.leaf(b);
      for a
      end for;
    end for;
    for u3 : leaf
      use configuration work.other_cfg;
      for x
      end for;
    end for;
    for u4 : leaf
      use open;
      for a
      end for;
    end for;
    for u5 : leaf
      for a
      end for;
    end for;
    for n0 : nothing
      for a
      end for;
    end for;
  end for;
end configuration;
