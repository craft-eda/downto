-- Through i1, t is INTEGER (LRM 6.5.3), so work.i1."=" takes integers
-- and no = of the instance accepts real literals. NVC 1.23.1 and GHDL
-- 6.1.0 reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 140..161 work.i1."="(1.0, 2.0) : error
-- CHECK-NEXT: 152..155 1.0 : universal_real
-- CHECK-NEXT: 157..160 2.0 : universal_real
-- CHECK-NEXT: t.vhd:140..161: error[DT0315]: no visible function "=" accepts universal_real, universal_real
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
package i1 is new work.gp generic map (t => integer);
package u is
  constant b : boolean := work.i1."="(1.0, 2.0);
end package;
