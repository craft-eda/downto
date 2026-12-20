-- Direct entity instantiations are unit dependencies of the architecture.
-- RUN: downto units leaf.vhd top.vhd | FileCheck %s
-- CHECK: work.top entity
-- CHECK-NEXT: arch rtl
-- CHECK-NEXT: deps work.leaf work.leaf(a) work.top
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
begin
  u1 : entity work.leaf(a);
  u2 : entity work.leaf;
end;
