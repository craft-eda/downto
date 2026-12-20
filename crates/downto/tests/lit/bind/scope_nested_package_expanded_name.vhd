-- A package declared in an architecture is a nested declarative region (LRM 12.1);
-- its items are reached through an expanded name (LRM 8.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 83..90 integer -> std.standard.integer@type
-- CHECK-NEXT: 127..134 integer -> std.standard.integer@type
-- CHECK-NEXT: 138..143 inner -> work.e(a).inner@package
-- CHECK-NEXT: 144..145 k -> work.e(a).inner.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  package inner is
    constant k : integer := 3;
  end package;
  constant m : integer := inner.k;
begin
end architecture;
