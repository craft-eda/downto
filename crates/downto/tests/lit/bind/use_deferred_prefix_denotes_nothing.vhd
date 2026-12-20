-- Once a use clause selects a package's members, the first segment of a later
-- use clause may be one of them; resolution reports it when it denotes
-- nothing (LRM 12.4).
-- RUN: not downto bind p.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..14 outer -> work.outer@package
-- CHECK-NEXT: 15..20 other -> work.outer.other@package
-- CHECK-NEXT: 26..32 nosuch -> unresolved
-- CHECK: e.vhd:26..32: error[DT0206]: nosuch is not declared
-- CHECK-NOT: error
-- FILE: p.vhd
package outer is
  package inner is
    constant k : integer := 1;
  end package;
  package other is
    constant m : integer := 2;
  end package;
end package;
-- FILE: e.vhd
use work.outer.other;
use nosuch.all;
entity e is
end entity;
