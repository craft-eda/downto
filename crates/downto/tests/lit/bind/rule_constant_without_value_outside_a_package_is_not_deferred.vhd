-- Only a package declaration declares deferred constants (LRM 4.8): a
-- constant without a value in an architecture is not one, and naming it
-- is not reported as naming a deferred constant early.
-- RUN: downto bind a.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture a.vhd
-- CHECK-NOT: DT0222
-- FILE: a.vhd
entity e is
end entity;
architecture a of e is
  constant b : integer;
  signal s : integer := b;
begin
end architecture;
