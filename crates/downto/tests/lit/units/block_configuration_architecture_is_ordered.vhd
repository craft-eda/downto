-- The architecture a configuration configures is analysed before it.
-- RUN: downto units cfg.vhd leaf.vhd | FileCheck %s
-- CHECK: work.cfg configuration of work.leaf
-- CHECK-NEXT: deps work.leaf work.leaf(b)
-- CHECK: order work.leaf(b)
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
-- FILE: cfg.vhd
configuration cfg of leaf is
  for b
  end for;
end;
