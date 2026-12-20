-- Configuration specifications in a declarative part bind instances.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 component c
-- CHECK-NEXT: 1 for u1 : c use entity work.leaf(rtl)
-- CHECK-NEXT: 2 for all : c use open
-- CHECK-NEXT: 3 for others : c use entity work.leaf generic map ((=> n 1))
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  component c
  end component;
  for u1 : c use entity work.leaf(rtl);
  for all : c use open;
  for others : c use entity work.leaf generic map (n => 1);
begin
end architecture;
