-- A context declaration uses a package whose context clause references the
-- context declaration. Each must be analysed before the other (LRM 13.5),
-- which the unit index reports once; the package still sees its own
-- declarations, and the context makes nothing of the package visible in it.
-- NVC 1.23.1 and GHDL 6.1.0 both reject the pair.
-- RUN: not downto bind lib2=c1.vhd lib2=p1.vhd 2>&1 | FileCheck %s
-- CHECK: lib2.c1 context
-- CHECK-NEXT: lib2 -> lib2@library
-- CHECK-NEXT: p1 -> lib2.p1@package
-- CHECK: lib2.p1 package
-- CHECK: 100..101 k -> lib2.p1.k@constant
-- CHECK-NEXT: 116..117 j -> lib2.p1.j@constant
-- CHECK: c1.vhd:41..43: error[DT0211]: circular dependency: lib2.c1 -> lib2.p1 -> lib2.c1
-- CHECK-NOT: error
-- FILE: c1.vhd
context c1 is
  library lib2;
  use lib2.p1.all;
end context;
-- FILE: p1.vhd
library lib2;
context lib2.c1;
package p1 is
  constant k : integer := 0;
  constant j : integer := k;
  alias g is j;
end package;
