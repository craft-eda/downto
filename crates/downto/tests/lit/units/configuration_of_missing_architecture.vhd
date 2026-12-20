-- The architecture a configuration names must exist.
-- RUN: not downto units leaf.vhd cfg.vhd 2>&1 | FileCheck %s
-- CHECK: work.cfg configuration of work.leaf
-- CHECK-NEXT: deps work.leaf
-- CHECK: cfg.vhd:35..36: error[DT0202]: no architecture work.leaf(c)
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
  for c
  end for;
end;
