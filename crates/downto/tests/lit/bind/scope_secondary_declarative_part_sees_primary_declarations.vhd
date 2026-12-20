-- Inside the architecture the entity's declarations are visible, so a use
-- clause there can name the entity's nested package (LRM 12.1, 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 107..108 e -> work.e@entity
-- CHECK-NEXT: 118..123 inner -> work.e.inner@package
-- CHECK-NEXT: 144..151 integer -> std.standard.integer@type
-- CHECK-NEXT: 155..156 k -> work.e.inner.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  package inner is
    constant k : integer := 1;
  end package;
end entity;
architecture a of e is
  use inner.all;
  constant c : integer := k;
begin
end architecture;
