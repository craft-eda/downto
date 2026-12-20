-- Configuration declarations nest block and component configurations with bindings.
-- RUN: downto hir c.vhd | FileCheck %s
-- CHECK: work.cfg configuration c.vhd
-- CHECK-NEXT: 0 use work.p.all
-- CHECK-NEXT: for rtl
-- CHECK-NEXT: for u1 : comp use entity work.leaf(arch) generic map ((=> w 4)) port map ((=> a b))
-- CHECK-NEXT: for all : other use configuration work.leaf_cfg
-- CHECK-NEXT: for others : third use open
-- CHECK-NEXT: for gen (1)
-- CHECK-NEXT: for u2, u3 : comp use entity work.leaf
-- CHECK-NEXT: for arch
-- CHECK-NOT: {{[a-z]}}
-- FILE: c.vhd
configuration cfg of top is
  use work.p.all;
  for rtl
    for u1 : comp
      use entity work.leaf(arch)
        generic map (w => 4)
        port map (a => b);
    end for;
    for all : other
      use configuration work.leaf_cfg;
    end for;
    for others : third
      use open;
    end for;
    for gen(1)
      for u2, u3 : comp
        use entity work.leaf;
        for arch
        end for;
      end for;
    end for;
  end for;
end configuration;
