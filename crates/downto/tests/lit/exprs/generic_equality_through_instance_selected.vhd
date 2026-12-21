-- The package also declares rec, so work.i1."=" has two candidates:
-- the = of t, which is INTEGER through i1 (LRM 6.5.3), and the = of
-- rec. NVC 1.23.1 accepts it; GHDL 6.1.0 rejects it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 180..197 work.i1."="(1, 2) : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 192..193 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 195..196 2 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
  type rec is record f : t; end record;
end package;
package i1 is new work.gp generic map (t => integer);
package u is
  constant b : boolean := work.i1."="(1, 2);
end package;
