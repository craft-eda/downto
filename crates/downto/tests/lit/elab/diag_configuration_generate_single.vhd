-- The generate specification of a block configuration of a for generate
-- statement whose parameter takes one value names that value (LRM 3.4.2);
-- the range of the parameter is shown with both of its bounds.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT: t.vhd:300..301: error[DT0449]: the value 1 of this generate specification does not belong to the range 0 to 0 of the parameter of generate statement g (LRM 3.4.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
  end component;
begin
  g : for i in 0 to 0 generate
    u : leaf;
  end generate;
end architecture;
configuration cfg of top is
  for rtl
    for g(1)
    end for;
  end for;
end configuration;
