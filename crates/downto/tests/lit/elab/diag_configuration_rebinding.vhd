-- A component configuration implies a configuration specification (LRM
-- 3.4.3), and a configuration specification may name an instance that is
-- bound already only with an incremental binding indication (7.3.1): one
-- with a generic map or a port map aspect (7.3.2.1). A binding indication
-- with an entity aspect and neither map, for an instance a configuration
-- specification binds, to an entity or to open, binds it again (DT0455).
-- With a map, an entity aspect completes a binding to open (7.3.2.2), and
-- one that names the entity of the primary binding rebinds its generics.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT:   u3: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   u4: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT: t.vhd:642..651: error[DT0455]: a configuration specification binds instance u1 of component leaf already, and the binding indication of this component configuration has neither a generic map nor a port map aspect, so it is not incremental and binds the instance again (LRM 3.4.3, 7.3.1, 7.3.2.1) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:704..713: error[DT0455]: a configuration specification binds instance u2 of component leaf already, and the binding indication of this component configuration has neither a generic map nor a port map aspect, so it is not incremental and binds the instance again (LRM 3.4.3, 7.3.1, 7.3.2.1) (in instance :top:u2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1);
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : positive := 2);
    port (d : in bit);
  end component;
  signal s : bit;
  for u1 : leaf use entity work.leaf(a) generic map (w => 2);
  for u2 : leaf use open;
  for u3 : leaf use open;
  for u4 : leaf use entity work.leaf(a);
begin
  u1 : leaf port map (d => s);
  u2 : leaf port map (d => s);
  u3 : leaf port map (d => s);
  u4 : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for u1 : leaf
      use entity work.leaf(a);
    end for;
    for u2 : leaf
      use entity work.leaf(a);
    end for;
    for u3 : leaf
      use entity work.leaf(a) port map (d => d);
    end for;
    for u4 : leaf
      use entity work.leaf(a) generic map (w => 3);
    end for;
  end for;
end configuration;
