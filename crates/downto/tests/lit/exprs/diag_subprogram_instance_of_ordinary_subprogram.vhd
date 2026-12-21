-- A subprogram instantiation names an uninstantiated subprogram (LRM
-- 4.4); simple has no generic list. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 81..87 simple : error
-- CHECK-NEXT: t.vhd:81..87: error[DT0354]: simple is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  function simple(x : integer) return integer;
  function b5 is new simple;
end package;
