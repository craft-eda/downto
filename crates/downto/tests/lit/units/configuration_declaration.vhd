-- A configuration depends on its entity, the architecture it configures and the entities it binds; bound architectures impose no order.
-- RUN: downto units leaf.vhd top.vhd cfg.vhd | FileCheck %s
-- CHECK: work.cfg configuration of work.top cfg.vhd:0..{{[0-9]+}}
-- CHECK-NEXT: deps work.leaf work.top work.top(rtl)
-- CHECK-NEXT: binds work.leaf(b)
-- CHECK: order work.leaf
-- CHECK-NEXT: order work.leaf(a)
-- CHECK-NEXT: order work.leaf(b)
-- CHECK-NEXT: order work.top
-- CHECK-NEXT: order work.top(rtl)
-- CHECK-NEXT: order work.cfg
-- FILE: leaf.vhd
entity leaf is
end;
architecture a of leaf is
begin
end;
architecture b of leaf is
begin
end;
-- FILE: top.vhd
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
      use entity work.leaf(b);
    end for;
  end for;
end configuration;
