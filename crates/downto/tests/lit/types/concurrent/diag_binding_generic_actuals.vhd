-- The actuals of the generic map of a binding indication that names an
-- entity, in a configuration specification or a component configuration,
-- have the types of the generics of that entity (LRM 7.3.2.2, 6.5.7).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:275..280: error[DT0302]: expression of type a string literal where type integer is required
-- CHECK-NEXT: t.vhd:448..449: error[DT0302]: expression of type universal_integer where type boolean is required
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (w : integer; flag : boolean := false);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
  end component;
  for u0 : leaf use entity work.leaf(a) generic map (w => "abc");
begin
  u0 : leaf;
  u1 : leaf;
end architecture;
configuration cfg of top is
  for rtl
    for u1 : leaf
      use entity work.leaf(a) generic map (w => 1, flag => 2);
    end for;
  end for;
end configuration;
