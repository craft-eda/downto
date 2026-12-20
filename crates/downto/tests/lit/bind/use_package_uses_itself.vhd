-- A package cannot name itself in a use clause of its own declaration: it
-- is not yet analysed (LRM 13.5), so the unit would depend on itself.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:46..50: error[DT0209]: a package cannot use itself
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
  use work.p.c;
end package;
