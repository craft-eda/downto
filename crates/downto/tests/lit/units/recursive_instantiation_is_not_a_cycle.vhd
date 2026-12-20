-- An architecture may instantiate its own design entity (LRM 13.5 orders only primary units).
-- RUN: downto units tree.vhd | FileCheck %s
-- CHECK: work.tree entity
-- CHECK-NEXT: arch rtl
-- CHECK-NEXT: deps work.tree
-- CHECK-NEXT: binds work.tree(rtl)
-- CHECK-NEXT: order work.tree
-- CHECK-NEXT: order work.tree(rtl)
-- CHECK-NOT: error
-- FILE: tree.vhd
entity tree is
  generic (d : natural);
end;
architecture rtl of tree is
begin
  g : if d > 0 generate
    u : entity work.tree(rtl) generic map (d => d - 1);
  end generate;
end;
