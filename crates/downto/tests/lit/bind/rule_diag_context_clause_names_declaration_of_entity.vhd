-- The prefix of a use clause denotes a package or library (LRM 12.4), and a
-- declaration of an entity is visible by selection only within the entity
-- and its architectures (LRM 12.3). The context clauses of an architecture
-- and of a configuration stand outside both (LRM 12.1, 13.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:{{[0-9.]+}}: error[DT0204]: work.e is an entity, expected a package
-- CHECK: e.vhd:{{[0-9.]+}}: error[DT0204]: work.e is an entity, expected a package
-- FILE: e.vhd
entity e is
  package inner is
    constant k : integer := 1;
  end package;
end entity;
use work.e.inner.k;
architecture a of e is
begin
end architecture;
use work.e.inner.all;
configuration c of e is
  for a
  end for;
end configuration;
