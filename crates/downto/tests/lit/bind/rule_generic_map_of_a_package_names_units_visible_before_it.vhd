-- The generic map of a generic-mapped package comes before the packages it
-- declares, so a use clause inside a nested package is not in effect there
-- (LRM 12.3): `q` in the generic map is the package nested in work.r, p
-- does not name work.q, and work.q naming p is no cycle (LRM 13.5), so `c`
-- resolves. NVC 1.23.1 and GHDL 6.1.0 both accept the design.
-- RUN: downto bind r.vhd p.vhd q.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK: 74..75 q -> work.r.q@package
-- CHECK-NEXT: 76..77 x -> work.r.q.x@constant
-- CHECK: work.q package q.vhd
-- CHECK: 71..72 c -> work.p.c@constant
-- CHECK-NOT: error
-- FILE: r.vhd
package r is
  package q is
    constant x : integer := 5;
  end package q;
end package;
-- FILE: p.vhd
use work.r.all;
package p is
  generic (n : integer);
  generic map (n => q.x);
  package z is
    use work.all;
  end package z;
  constant c : integer := n;
end package;
-- FILE: q.vhd
use work.p.all;
package q is
  constant x : integer := 1;
  alias y is c;
end package;
