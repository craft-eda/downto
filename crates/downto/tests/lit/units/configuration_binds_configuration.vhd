-- A binding to a configuration depends on that configuration.
-- RUN: downto units leaf.vhd cfgs.vhd | FileCheck %s
-- CHECK: work.leaf_cfg configuration of work.leaf
-- CHECK-NEXT: deps work.leaf work.leaf(a)
-- CHECK-NOT: binds
-- CHECK: work.top_cfg configuration of work.top
-- CHECK-NEXT: deps work.leaf_cfg work.top work.top(rtl)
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
-- FILE: cfgs.vhd
configuration leaf_cfg of leaf is
  for a
  end for;
end;
configuration top_cfg of top is
  for rtl
    for u : leaf
      use configuration work.leaf_cfg;
    end for;
  end for;
end;
