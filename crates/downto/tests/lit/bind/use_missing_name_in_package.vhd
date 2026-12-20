-- The suffix of a use clause must identify a declaration of the package
-- (LRM 12.4, 8.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 64..68 nope -> unresolved
-- CHECK: e.vhd:64..68: error[DT0214]: nope is not declared in package work.p
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
use work.p.nope;
entity e is
end entity;
