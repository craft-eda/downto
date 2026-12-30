-- A context clause stands outside the entity and its architectures (LRM
-- 12.1, 13.1), so an entity in the prefix of its use clause is an error (LRM
-- 12.4), which is reported once.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0204]: work.e is an entity, expected a package
-- CHECK-NEXT: error[DT0204]: work.e is an entity, expected a package
-- CHECK-NEXT: error[DT0204]: work.e is an entity, expected a package
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  constant c : integer := 2;
  package inner is
    constant k : integer := 1;
  end package;
end entity;
use work.e.c;
architecture a of e is
begin
end architecture;
use work.e.inner.k;
use work.e.inner.all;
configuration cfg of e is
  for a
  end for;
end configuration;
