-- A use clause that selects from a package an earlier use clause made
-- visible identifies a declaration of the package (LRM 12.3 f, 12.4), also
-- where it is the first in the context clause to select from a package.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.n entity e.vhd
-- CHECK-NEXT: work -> work@library
-- CHECK-NEXT: p -> work.p@package
-- CHECK-NEXT: p -> work.p@package
-- CHECK-NEXT: nope -> unresolved
-- CHECK-NEXT: p -> work.p@package
-- CHECK-NEXT: nope2 -> unresolved
-- CHECK-NOT: error
-- CHECK: error[DT0214]: nope is not declared in package work.p
-- CHECK-NEXT: error[DT0214]: nope2 is not declared in package work.p
-- CHECK-NEXT: error[DT0214]: nope3 is not declared in package work.p
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant k : integer := 1;
end package;
use work.p;
use p.nope, p.nope2;
entity n is
end entity;
use work.all;
use p.nope3.all;
entity m is
end entity;
