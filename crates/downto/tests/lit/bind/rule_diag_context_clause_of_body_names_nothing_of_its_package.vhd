-- A use clause before a package body is an error where its suffix is not
-- declared in the package: a declaration of the body is not visible by
-- selection from outside it (LRM 12.3 f, 12.4).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: k -> work.p.k@constant
-- CHECK: error[DT0214]: c is not declared in package work.p
-- CHECK-NEXT: error[DT0214]: nope is not declared in package work.p
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant k : integer := 1;
end package;
use work.p.k, work.p.c, work.p.nope;
package body p is
  constant c : integer := k;
end package body;
