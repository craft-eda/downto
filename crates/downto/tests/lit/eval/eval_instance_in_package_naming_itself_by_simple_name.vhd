-- Inside a package, its own simple name denotes the package as declared
-- there (LRM 12.3), even where `use work.all` also makes the library unit
-- of that name visible: `p.c` inside p is no dependence of p on itself
-- (LRM 13.5), so the instance p declares keeps its generic values and
-- static classes. NVC 1.23.1 and GHDL 6.1.0 both accept the design.
-- RUN: downto eval e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT:   constant work.p.c = 3
-- CHECK-NEXT:   constant work.p.d = 3
-- CHECK-NEXT:   constant work.p.e = 5
-- CHECK-NOT: {{[a-z]}}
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
