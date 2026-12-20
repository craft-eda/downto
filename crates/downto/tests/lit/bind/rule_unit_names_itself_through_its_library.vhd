-- A design unit cannot name itself through its library: it would have to be
-- analysed before itself (LRM 13.5).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:48..50: error[DT0211]: design unit work.gp depends on itself
-- CHECK: e.vhd:242..244: error[DT0211]: design unit work.gi depends on itself
-- CHECK-NOT: error
-- FILE: e.vhd
package gp is
  generic (package ip is new work.gp generic map (<>));
  constant k : integer := 1;
end package;
package g2 is
  generic (n : integer);
  constant k : integer := n;
end package;
package gi is new work.g2 generic map (n => work.gi.k);
