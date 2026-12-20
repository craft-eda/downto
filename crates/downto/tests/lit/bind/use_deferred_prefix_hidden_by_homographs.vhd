-- Two nested packages of one name made visible by use clauses hide each
-- other, so the prefix denotes neither, whether or not a member is used later
-- (LRM 12.4).
-- RUN: not downto bind p.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..11 o2 -> work.o2@package
-- CHECK-NEXT: 21..25 work -> work@library
-- CHECK-NEXT: 26..31 outer -> work.outer@package
-- CHECK-NEXT: 41..46 inner -> unresolved
-- CHECK: e.vhd:41..46: error[DT0207]: inner is ambiguous: use clauses make package work.o2.inner and package work.outer.inner visible, which hide each other
-- CHECK-NOT: error
-- FILE: p.vhd
package outer is
  package inner is
    constant k : integer := 1;
  end package;
end package;
package o2 is
  package inner is
    constant k : integer := 3;
  end package;
end package;
-- FILE: e.vhd
use work.o2.all;
use work.outer.all;
use inner.all;
entity e is
end entity;
