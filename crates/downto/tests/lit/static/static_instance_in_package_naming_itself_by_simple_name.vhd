-- Inside a package, its own simple name denotes the package as declared
-- there (LRM 12.3), even where `use work.all` also makes the library unit
-- of that name visible: `p.c` inside p is no dependence of p on itself
-- (LRM 13.5), so the instance p declares keeps its generic values and
-- static classes. NVC 1.23.1 and GHDL 6.1.0 both accept the design.
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant c : local subtype local
-- CHECK-NEXT:   138..139 3 : local
-- CHECK-NEXT:   alias d : local subtype local
-- CHECK-NEXT:   154..157 p.c : local
-- CHECK-NEXT:   203..204 5 : local
-- CHECK-NEXT:   constant e : local subtype local
-- CHECK-NEXT:   233..236 i.k : local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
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
