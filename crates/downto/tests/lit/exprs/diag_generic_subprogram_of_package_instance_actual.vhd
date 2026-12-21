-- Through instance i1, t is INTEGER, so conv has the profile [boolean
-- return integer] and to_r, which returns REAL, does not conform (LRM
-- 4.4, 6.5.3, 4.10). NVC 1.23.1 rejects it; GHDL 6.1.0 crashes.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 530..534 to_r : error
-- CHECK-NEXT: 563..574 s(true) + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 563..570 s(true) : std.standard.integer via work.u.s
-- CHECK-NEXT: 565..569 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 573..574 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:530..534: error[DT0350]: no visible subprogram to_r has a profile conforming to generic conv (LRM 6.5.6.2, 4.10)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t);
  function mk generic (type u; function conv(x : u) return t) parameter (x : u) return t;
end package;
package body gp is
  function mk generic (type u; function conv(x : u) return t) parameter (x : u) return t is
  begin
    return conv(x);
  end function;
end package body;
package i1 is new work.gp generic map (t => integer);
package u is
  function to_i(b : boolean) return integer;
  function to_r(b : boolean) return real;
  function s is new work.i1.mk generic map (u => boolean, conv => to_r);
  constant c : integer := s(true) + 1;
end package;
