-- A component configuration for `all` applies to every instance of the
-- component, those an earlier one names among them (DT0448), and binds
-- incrementally one a configuration specification binds (LRM 3.4.3,
-- 7.3.1, 7.3.2.1); one for `others` after it applies to none.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   x0: work.leaf(a) [component leaf]
-- CHECK-NEXT:   x1: work.leaf(b) [component leaf]
-- CHECK-NEXT:   x2: not elaborated
-- CHECK-NEXT: t.vhd:429..439: error[DT0448]: this component configuration applies to instance x0 of component leaf, which a component configuration before it in the same block configuration configures already (LRM 3.4.2, 3.4.3) (in instance :top:x0)
-- CHECK-NEXT: t.vhd:429..439: error[DT0455]: the entity aspect of this component configuration is entity work.leaf(b), but the configuration specification that binds instance x2 of component leaf has entity work.leaf(a); an incremental binding indication names the same entity and architecture, or the same configuration (LRM 7.3.2.1) (in instance :top:x2)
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
  for x2 : leaf use entity work.leaf(a);
begin
  x0 : leaf;
  x1 : leaf;
  x2 : leaf;
end architecture;
configuration cfg of top is
  for rtl
    for x0 : leaf
      use entity work.leaf(a);
    end for;
    for all : leaf
      use entity work.leaf(b);
    end for;
    for others : leaf
      use entity work.leaf(a);
    end for;
  end for;
end configuration;
