-- A type is not visible before its declaration (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..61 t -> unresolved
-- CHECK-NEXT: e.vhd:60..61: error[DT0213]: t is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : t;
  type t is range 0 to 3;
begin
end architecture;
