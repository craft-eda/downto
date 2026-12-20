-- The prefix of a use clause that names an entity cannot be selected from
-- (LRM 12.4).
-- RUN: not downto bind p.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..12 ent -> work.ent@entity
-- CHECK-NEXT: 18..22 work -> work@library
-- CHECK-NEXT: 23..28 outer -> work.outer@package
-- CHECK-NEXT: 38..41 ent -> work.ent@entity
-- CHECK: e.vhd:38..41: error[DT0215]: entity work.ent is not a package or library
-- CHECK-NOT: error
-- FILE: p.vhd
package outer is
  package inner is
    constant k : integer := 1;
  end package;
end package;
entity ent is
end entity;
-- FILE: e.vhd
use work.ent;
use work.outer.all;
use ent.all;
entity e is
end entity;
