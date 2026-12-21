-- A package instantiation names an uninstantiated package (LRM 4.9),
-- one with a generic clause (LRM 4.7); plain has none. Its actuals are
-- deferred, not reported again. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 92..102 work.plain : error
-- CHECK-NEXT: 121..122 4 : deferred (association)
-- CHECK-NEXT: t.vhd:92..102: error[DT0354]: plain is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package plain is
  constant W : natural := 1;
end package;
package u is
  package pn is new work.plain generic map (W => 4);
end package;
