-- A generic actual of a binding indication, in a configuration
-- specification or a component configuration, must belong to the subtype of
-- the generic of the bound entity (LRM 14.3.3.2); the error points at the
-- actual.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   u0: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:   u1: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT: t.vhd:256..257: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive, as the value of generic w of the bound entity (LRM 14.3.3.2) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:414..416: error[DT0400]: value -1 is outside the range 1 to 2147483647 of positive, as the value of generic w of the bound entity (LRM 14.3.3.2) (in instance :top:u1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
  end component;
  for u0 : leaf use entity work.leaf(a) generic map (w => 0);
begin
  u0 : leaf;
  u1 : leaf;
end architecture;
configuration cfg of top is
  for rtl
    for u1 : leaf
      use entity work.leaf(a) generic map (w => -1);
    end for;
  end for;
end configuration;
