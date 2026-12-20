-- Entity declarative items are visible in the architecture because it extends
-- the entity's region (LRM 12.1).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 integer -> std.standard.integer@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 71..72 e -> work.e@entity
-- CHECK-NEXT: 89..96 integer -> std.standard.integer@type
-- CHECK-NEXT: 100..101 k -> work.e.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  constant k : integer := 5;
end entity;
architecture a of e is
  signal s : integer := k;
begin
end architecture;
