-- A type is neither a container nor a value, so it cannot prefix a selected
-- name (LRM 8.3); enumeration literals are not declared inside their type.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 91..98 integer -> std.standard.integer@type
-- CHECK-NEXT: 120..125 state -> work.e(a).state@type
-- CHECK-NEXT: 129..134 state -> work.e(a).state@type
-- CHECK-NEXT: 135..139 idle -> unresolved
-- CHECK-NEXT: 156..163 integer -> std.standard.integer@type
-- CHECK-NEXT: 167..174 integer -> std.standard.integer@type
-- CHECK-NEXT: 175..176 k -> unresolved
-- CHECK-NEXT: e.vhd:135..139: error[DT0215]: type state cannot be selected from
-- CHECK-NEXT: e.vhd:175..176: error[DT0215]: type integer cannot be selected from
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type state is (idle, run);
  constant k : integer := 1;
  constant x : state := state.idle;
  constant y : integer := integer.k;
begin
end architecture;
