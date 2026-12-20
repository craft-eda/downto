-- The suffix after a library prefix shall name a primary unit of that
-- library (LRM 8.3, 13.1); work has no unit nopkg.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 62..69 integer -> std.standard.integer@type
-- CHECK-NEXT: 73..77 work -> work@library
-- CHECK-NEXT: 78..83 nopkg -> unresolved
-- CHECK-NEXT: 84..85 c -> unresolved
-- CHECK-NEXT: e.vhd:78..83: error[DT0202]: nopkg is not declared in library work
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant k : integer := work.nopkg.c;
begin
end architecture;
