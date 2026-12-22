-- The maps of a configuration instance associate the formals of the entity
-- the configuration configures, and are typed as an entity instance's (LRM
-- 7.3.2.2, 11.7.1, 6.5.7). The generate specification of a block
-- configuration of a for generate statement is a discrete range or an
-- expression of the type of the generate parameter (LRM 3.4.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:383..388: error[DT0302]: expression of type a string literal where type integer is required
-- CHECK-NEXT: t.vhd:480..481: error[DT0302]: expression of type boolean where type bit is required
-- CHECK-NEXT: t.vhd:505..518: error[DT0351]: generic w has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:697..701: error[DT0302]: expression of type boolean where type integer is required
-- CHECK-NEXT: t.vhd:823..824: error[DT0302]: expression of type universal_integer where type state is required
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (w : integer);
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
configuration leaf_cfg of leaf is
  for a
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  type state is (idle, busy, done);
  signal s : bit;
  signal v : boolean;
begin
  u0 : configuration work.leaf_cfg generic map (w => "abc") port map (d => s);
  u1 : configuration work.leaf_cfg generic map (w => 1) port map (d => v);
  u2 : configuration work.leaf_cfg port map (d => s);
  g : for i in 0 to 3 generate
  end generate;
  h : for k in state generate
  end generate;
end architecture;
configuration cfg of top is
  for rtl
    for g(true)
    end for;
    for g(1 to 2)
    end for;
    for h(busy)
    end for;
    for h(idle to busy)
    end for;
    for h(3)
    end for;
  end for;
end configuration;
