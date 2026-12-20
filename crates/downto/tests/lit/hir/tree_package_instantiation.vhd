-- A package instantiation names the uninstantiated package and keeps its generic map.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.q package instance p.vhd
-- CHECK-NEXT: new work.gp generic map ((=> t bit) (=> width 4))
-- CHECK-NEXT: work.r package instance p.vhd
-- CHECK-NEXT: new work.gp
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package q is new work.gp generic map (t => bit, width => 4);
package r is new work.gp;
