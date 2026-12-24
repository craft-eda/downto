-- A second declaration of a constant is reported as that alone, also when it
-- has no value outside a package declaration (LRM 6.4.2.2).
-- RUN: not downto bind a.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: DT0223
-- CHECK: a.vhd:87..88: error[DT0208]: c is already declared in this declarative region
-- CHECK-NOT: DT0223
-- FILE: a.vhd
entity e is
end entity;
architecture a of e is
  constant c : integer := 1;
  constant c : integer;
begin
end architecture;
