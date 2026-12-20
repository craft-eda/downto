-- A unit name the index rejects, such as an entity instantiation through an
-- invisible library or a configuration of a missing architecture, is
-- reported once by the index: its prefix and the items configured inside
-- the missing block report nothing further.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:191..197: error[DT0200]: library periph is not visible here
-- CHECK-NEXT: e.vhd:320..329: error[DT0202]: no architecture work.leaf(structure)
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf_c is
  end component;
begin
  u0 : entity periph.leaf;
  g : for i in 0 to 1 generate
    u : leaf_c;
  end generate;
end architecture;
configuration cfg of leaf is
  for structure
    for g
      for u : leaf_c use entity work.leaf(rtl); end for;
    end for;
  end for;
end configuration;
