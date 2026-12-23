-- A package whose context clause names the package itself through its
-- library depends on itself (LRM 13.5), which the unit index reports: the
-- package is not yet in its library there, so the clause selects nothing
-- from it, and the rest of the context, STD.STANDARD included, stays
-- visible. A name the clause might have made visible is not reported again.
-- NVC 1.23.1 and GHDL 6.1.0 both reject the clause.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: m -> unresolved
-- CHECK: bit -> std.standard.bit@type
-- CHECK: e.vhd:9..10: error[DT0211]: design unit work.p depends on itself
-- CHECK-NOT: error
-- FILE: e.vhd
use work.p.m;
package p is
  subtype x is bit;
  alias g is m;
end package;
