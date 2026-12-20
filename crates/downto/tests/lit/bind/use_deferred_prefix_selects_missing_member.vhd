-- A use clause selecting a member that a nested package does not declare
-- (LRM 12.4).
-- RUN: not downto bind p.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..14 outer -> work.outer@package
-- CHECK-NEXT: 24..29 inner -> work.outer.inner@package
-- CHECK-NEXT: 30..36 nosuch -> unresolved
-- CHECK: e.vhd:30..36: error[DT0214]: nosuch is not declared in package inner
-- CHECK-NOT: error
-- FILE: p.vhd
package outer is
  package inner is
    constant k : integer := 1;
  end package;
end package;
-- FILE: e.vhd
use work.outer.all;
use inner.nosuch;
entity e is
end entity;
