-- The context clause of an architecture lies outside the declarative region
-- of the entity, whose declarations are not visible there (LRM 12.1, 13.4):
-- only the index's diagnostic is reported, once.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 93..98 inner -> unresolved
-- CHECK-NEXT: 122..123 e -> work.e@entity
-- CHECK-NEXT: 142..149 integer -> std.standard.integer@type
-- CHECK-NEXT: 153..154 k -> unresolved
-- CHECK: e.vhd:93..98: error[DT0200]: inner is not visible in a context clause
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  package inner is
    constant k : integer := 1;
  end package;
end entity;
use inner.all;
architecture a of e is
  constant c : integer := k;
begin
end architecture;
