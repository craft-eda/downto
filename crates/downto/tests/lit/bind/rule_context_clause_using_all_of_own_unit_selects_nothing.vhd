-- A package whose context clause uses all of the package itself depends on
-- itself (LRM 13.5), which the unit index reports once. The package is not
-- yet in its library there, so the clause makes nothing visible, and the
-- package's own declarations and STD.STANDARD resolve as without it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 44..47 bit -> std.standard.bit@type
-- CHECK-NEXT: 62..63 x -> work.p.x@subtype
-- CHECK: e.vhd:9..10: error[DT0211]: design unit work.p depends on itself
-- CHECK-NOT: error
-- FILE: e.vhd
use work.p.all;
package p is
  subtype x is bit;
  alias g is x;
end package;
