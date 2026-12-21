-- The actual of a generic package is an instance (LRM 6.5.7.2), not
-- the uninstantiated package itself. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 197..204 work.gp : error
-- CHECK-NEXT: t.vhd:197..204: error[DT0350]: gp is not a package instance (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (N : natural);
end package;
package user is
  generic (package p is new work.gp generic map (<>));
end package;
package u is
  package b2 is new work.user generic map (p => work.gp);
end package;
