-- at0 returns p.t, which is INTEGER through u4 (LRM 6.5.3, 6.5.5), so
-- its value is no REAL. NVC 1.23.1 rejects it; GHDL 6.1.0 crashes.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 502..515 (others => 0) : work.g4.vec
-- CHECK-NEXT: 513..514 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 540..554 work.u4.at0(v) : error
-- CHECK-NEXT: 552..553 v : work.g4.vec
-- CHECK-NEXT: t.vhd:540..554: error[DT0302]: expression of type integer where type real is required
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t; N : natural);
  type vec is array (0 to N - 1) of t;
end package;
package user is
  generic (package p is new work.gp generic map (<>));
  function at0(v : p.vec) return p.t;
end package;
package body user is
  function at0(v : p.vec) return p.t is
  begin
    return v(0);
  end function;
end package body;
package g4 is new work.gp generic map (t => integer, N => 4);
package u4 is new work.user generic map (p => work.g4);
package u is
  constant v : work.g4.vec := (others => 0);
  constant c : real := work.u4.at0(v);
end package;
