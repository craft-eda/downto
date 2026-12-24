-- Only a package declaration declares deferred constants (LRM 4.8): a
-- constant without a value in an architecture is an error (LRM 6.4.2.2),
-- and naming it is not reported as naming a deferred constant early too.
-- RUN: not downto bind a.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture a.vhd
-- CHECK: a.vhd:58..59: error[DT0223]: constant b has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK-NOT: DT0222
-- FILE: a.vhd
entity e is
end entity;
architecture a of e is
  constant b : integer;
  signal s : integer := b;
begin
end architecture;
