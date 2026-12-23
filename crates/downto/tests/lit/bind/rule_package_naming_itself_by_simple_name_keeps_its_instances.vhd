-- Inside a package, its own simple name denotes the package as declared
-- there (LRM 12.3), even where `use work.all` also makes the library unit
-- of that name visible: `p.c` inside p is no dependence of p on itself
-- (LRM 13.5), so the instance p declares keeps its generic values and
-- static classes. NVC 1.23.1 and GHDL 6.1.0 both accept the design.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK: 154..155 p -> work.p@package
-- CHECK-NEXT: 156..157 c -> work.p.c@constant
-- CHECK: 233..234 i -> work.p.i@package-instance
-- CHECK-NEXT: 235..236 k -> work.p.i.k@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package g is
  generic (n : integer := 1);
  constant k : integer := n;
end package;
use work.all;
package p is
  constant c : integer := 3;
  alias d is p.c;
  package i is new work.g generic map (n => 5);
  constant e : integer := i.k;
end package;
