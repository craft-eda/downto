-- The name of an entity is the prefix of a declaration of an architecture
-- only within that architecture (LRM 8.3) and after the declaration (LRM
-- 12.3): not in the entity, nor in another architecture of it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0214]: k is not declared in entity work.e
-- CHECK-NEXT: error[DT0214]: k is not declared in entity work.e
-- CHECK-NEXT: error[DT0214]: k is not declared in entity work.e
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  constant c : integer := e.k;
end entity;
architecture a of e is
  constant l : integer := e.k;
  constant k : integer := 1;
begin
end architecture;
architecture b of e is
  constant l : integer := e.k;
begin
end architecture;
