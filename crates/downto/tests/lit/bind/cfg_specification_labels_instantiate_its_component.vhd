-- The labels of a configuration specification or component configuration
-- must denote instances of its component, made by component instantiation
-- statements (LRM 7.3.1, 3.4.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:200..202: error[DT0218]: u1 is an instance of component c1, not of component c2
-- CHECK-NEXT: e.vhd:241..243: error[DT0218]: u2 instantiates a design entity, not a component
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
end entity;
architecture rtl of leaf is
begin
end architecture;
entity cs is
end entity;
architecture a of cs is
  component c1 is end component;
  component c2 is end component;
  for u1 : c2 use entity work.leaf(rtl);
  for u2 : c1 use entity work.leaf(rtl);
  for u3 : c1 use entity work.leaf(rtl);
begin
  u1 : c1;
  u2 : entity work.leaf(rtl);
  u3 : component c1;
end architecture;
