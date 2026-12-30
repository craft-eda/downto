-- Within an architecture the name of its entity is the prefix of an expanded
-- name of a declaration of the architecture, as of one of the entity (LRM
-- 8.3, 12.3, 12.2 note 2).
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: e -> work.e@entity
-- CHECK: e -> work.e@entity
-- CHECK-NEXT: k -> work.e(a).k@constant
-- CHECK: work -> work@library
-- CHECK-NEXT: e -> work.e@entity
-- CHECK-NEXT: k -> work.e(a).k@constant
-- CHECK: e -> work.e@entity
-- CHECK-NEXT: c -> work.e.c@constant
-- CHECK: e -> work.e@entity
-- CHECK-NEXT: k -> work.e(a).k@constant
-- CHECK-NEXT: e -> work.e@entity
-- CHECK-NEXT: b -> work.e(a).b@label
-- CHECK-NEXT: k -> work.e(a).b.k@constant
-- CHECK-NOT: unresolved
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  constant c : integer := 1;
end entity;
architecture a of e is
  constant k : integer := 2;
  constant l : integer := e.k;
  constant m : integer := work.e.k;
  constant n : integer := e.c;
begin
  b : block is
    constant k : integer := 3;
    constant o : integer := e.k + e.b.k;
  begin
  end block;
end architecture;
