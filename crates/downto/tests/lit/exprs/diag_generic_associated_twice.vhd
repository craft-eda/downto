-- Each formal generic is associated at most once (LRM 6.5.7.2). NVC and
-- GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 244..245 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 256..257 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 259..264 LIMIT : error
-- CHECK-NEXT: t.vhd:259..264: error[DT0352]: generic limit is associated more than once (LRM 6.5.7.2)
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
  package tw is new work.gp generic map (t => integer, K => 0, LIMIT => 2, LIMIT => 3, combine => "-");
end package;
