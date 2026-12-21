-- An alias of the = of t declared in the generic package denotes, seen
-- through i1, the = of INTEGER (LRM 6.5.3, 6.6.3), as does an alias of
-- work.i1."=". NVC 1.23.1 accepts it; GHDL 6.1.0 rejects work.i1.eq.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 180..196 work.i1.eq(1, 2) : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 191..192 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 194..195 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 285..294 eq2(3, 4) : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 289..290 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 292..293 4 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
  alias eq is "="[t, t return boolean];
end package;
package i1 is new work.gp generic map (t => integer);
package u is
  constant c : boolean := work.i1.eq(1, 2);
  alias eq2 is work.i1."="[integer, integer return boolean];
  constant d : boolean := eq2(3, 4);
end package;
