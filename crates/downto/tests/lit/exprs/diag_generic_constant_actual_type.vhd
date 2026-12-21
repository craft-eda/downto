-- The actual of a generic constant is an expression of the formal's type
-- (LRM 6.5.7.2); 2.5 is not an integer. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 244..245 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 256..259 2.5 : error
-- CHECK-NEXT: t.vhd:256..259: error[DT0302]: expression of type universal_real where type integer is required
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
  package wt is new work.gp generic map (t => integer, K => 0, LIMIT => 2.5, combine => "-");
end package;
