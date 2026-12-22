-- A component configuration for `others` applies to the instances of its
-- component that no configuration specification of the block names (LRM
-- 7.3.1, 3.4.3): y0 keeps the binding of its specification, y1 takes the
-- component configuration's.
-- RUN: downto elab --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   y0: work.leaf(a) [component leaf]
-- CHECK-NEXT:   y1: work.leaf(b) [component leaf]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
  end component;
  for y0 : leaf use entity work.leaf(a);
begin
  y0 : leaf;
  y1 : leaf;
end architecture;
configuration cfg of top is
  for rtl
    for others : leaf
      use entity work.leaf(b);
    end for;
  end for;
end configuration;
