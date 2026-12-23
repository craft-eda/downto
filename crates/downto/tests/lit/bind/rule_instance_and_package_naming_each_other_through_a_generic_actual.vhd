-- A package instance names q by its simple name in its generic map, where
-- the `use work.all` of its context clause is in effect, and q names the
-- instance back: each needs the other analysed first (LRM 13.5). The
-- cycle is reported once and neither looks into the other. NVC 1.23.1 and
-- GHDL 6.1.0 both reject the pair.
-- RUN: not downto bind g.vhd q.vhd gi.vhd 2>&1 | FileCheck %s
-- CHECK: work.gi package instance gi.vhd
-- CHECK: 52..53 q -> work.q@package
-- CHECK-NEXT: 54..55 x -> unresolved
-- CHECK: work.q package q.vhd
-- CHECK: 72..73 k -> unresolved
-- CHECK: gi.vhd:52..53: error[DT0211]: circular dependency: work.gi -> work.q -> work.gi
-- CHECK-NOT: error
-- FILE: g.vhd
package g is
  generic (n : integer := 1);
  constant k : integer := n;
end package;
-- FILE: q.vhd
use work.gi.all;
package q is
  constant x : integer := 2;
  alias y is k;
end package;
-- FILE: gi.vhd
use work.all;
package gi is new g generic map (n => q.x);
