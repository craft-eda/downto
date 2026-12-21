-- The actual of a generic subprogram must conform to the formal's profile
-- with t replaced by its actual (LRM 6.5.6.2, 4.10); no visible "and"
-- takes and returns integer. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 244..245 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 256..257 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 270..275 "and" : error
-- CHECK-NEXT: t.vhd:270..275: error[DT0350]: no visible subprogram "and" has a profile conforming to generic combine (LRM 6.5.6.2, 4.10)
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
  package sp is new work.gp generic map (t => integer, K => 0, LIMIT => 2, combine => "and");
end package;
