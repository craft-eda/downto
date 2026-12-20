-- The prefix of `L.X.all` must denote a package, not an entity (LRM 12.4).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 33..34 d -> work.d@entity
-- CHECK: e.vhd:33..34: error[DT0204]: work.d is an entity, expected a package
-- CHECK-NOT: error
-- FILE: e.vhd
entity d is
end entity;
use work.d.all;
entity e is
end entity;
