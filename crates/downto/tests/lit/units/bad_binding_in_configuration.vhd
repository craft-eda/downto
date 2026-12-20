-- An entity aspect naming an absent architecture is diagnosed at the architecture name.
-- RUN: not downto units leaf.vhd cfg.vhd 2>&1 | FileCheck %s
-- CHECK: cfg.vhd:82..84: error[DT0202]: no architecture work.leaf(zz)
-- FILE: leaf.vhd
entity leaf is
end;
architecture a of leaf is
begin
end;
architecture b of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
  component leaf is
  end component;
begin
  u : leaf;
end;
-- FILE: cfg.vhd
configuration cfg of top is
  for rtl
    for u : leaf
      use entity work.leaf(zz);
    end for;
  end for;
end;
