-- Library units of one name made visible by two use clauses of library
-- names hide each other (LRM 12.4).
-- RUN: not downto bind l1=a1.vhd l2=a2.vhd p.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 20..22 l1 -> l1@library
-- CHECK-NEXT: 32..34 l2 -> l2@library
-- CHECK-NEXT: 44..48 work -> work@library
-- CHECK-NEXT: 49..54 outer -> work.outer@package
-- CHECK-NEXT: 64..69 pkg_a -> unresolved
-- CHECK: e.vhd:64..69: error[DT0207]: pkg_a is ambiguous: use clauses make package l1.pkg_a and package l2.pkg_a visible, which hide each other
-- CHECK-NOT: error
-- FILE: a1.vhd
package pkg_a is
  constant k : integer := 1;
end package;
-- FILE: a2.vhd
package pkg_a is
  constant k : integer := 2;
end package;
-- FILE: p.vhd
package outer is
  constant m : integer := 0;
end package;
-- FILE: e.vhd
library l1, l2;
use l1.all;
use l2.all;
use work.outer.all;
use pkg_a.all;
entity e is
end entity;
