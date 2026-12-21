-- A generic constant without a default needs an actual (LRM 6.5.6.2).
-- NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 204..211 work.gp : error
-- CHECK-NEXT: 244..245 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:204..211: error[DT0351]: generic limit has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (
    type t;
    K : t;
    LIMIT : natural;
    function combine(a, b : t) return t;
    function "+"(a, b : t) return t is <>
  );
end package;
package u is
  package ms is new work.gp generic map (t => integer, K => 0, combine => "-");
end package;
