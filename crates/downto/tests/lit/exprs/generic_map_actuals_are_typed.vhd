-- Generic map actuals, named or positional (LRM 6.5.7.2): integer for the
-- generic type, constants of that type, "-" for the subprogram generic
-- and the visible "+" for the box default (LRM 6.5.6.2). Members seen
-- through each instance are typed with t replaced by integer (LRM 6.5.3).
-- GHDL accepts it; NVC rejects the positional map, which the text allows.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 436..437 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 448..449 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 518..519 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 521..522 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 556..592 ok.both(ok.START, 1) + ps.both(1, 2) : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 556..576 ok.both(ok.START, 1) : std.standard.integer via work.u.ok.both
-- CHECK-NEXT: 564..572 ok.START : std.standard.integer
-- CHECK-NEXT: 574..575 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 579..592 ps.both(1, 2) : std.standard.integer via work.u.ps.both
-- CHECK-NEXT: 587..588 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 590..591 2 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (
    type t;
    K : t;
    LIMIT : natural;
    function combine(a, b : t) return t;
    function "+"(a, b : t) return t is <>
  );
  constant START : t := K;
  function both(a, b : t) return t;
end package;
package body gp is
  function both(a, b : t) return t is
  begin
    return combine(a, b) + b;
  end function;
end package body;
package u is
  package ok is new work.gp generic map (t => integer, K => 0, LIMIT => 2, combine => "-");
  package ps is new work.gp generic map (integer, 0, 2, "-");
  constant c : integer := ok.both(ok.START, 1) + ps.both(1, 2);
end package;
