-- A specification that names the component by an alias binds the instances
-- of the component (LRM 6.6.1), so one that names u1 by the other name
-- binds it again, which is an error (LRM 7.3.1).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT: t.vhd:239..241: error[DT0445]: this configuration specification binds instance u1 of component leaf, which a configuration specification before it binds already (LRM 7.3.1) (in instance :top:u1)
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
  alias la is leaf;
  for u1 : leaf use entity work.leaf(a);
  for u1 : la use entity work.leaf(a);
begin
  u1 : la;
end architecture;
