-- A generic subprogram with the box default and no actual takes the
-- conforming subprogram directly visible at the instantiation (LRM
-- 6.5.6.2); bit_vector has no "+". NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 204..211 work.gp : error
-- CHECK-NEXT: 247..250 "0" : std.standard.bit_vector
-- CHECK-NEXT: 261..262 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:204..211: error[DT0350]: no visible subprogram "+" has a profile conforming to generic "+" (default <>) (LRM 6.5.6.2, 4.10)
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
  package bx is new work.gp generic map (t => bit_vector, K => "0", LIMIT => 2, combine => "and");
end package;
