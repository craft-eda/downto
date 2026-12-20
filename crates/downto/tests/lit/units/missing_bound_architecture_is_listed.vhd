-- An architecture named in an entity aspect is bound at elaboration: an absent one is listed, not diagnosed.
-- RUN: downto units leaf.vhd cfg.vhd 2>&1 | FileCheck %s
-- CHECK: work.cfg configuration of work.top
-- CHECK-NEXT: deps work.leaf work.top work.top(rtl)
-- CHECK-NEXT: unresolved work.leaf(zz)
-- CHECK-NOT: error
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
