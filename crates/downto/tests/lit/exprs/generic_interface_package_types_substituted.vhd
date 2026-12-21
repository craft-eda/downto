-- Through u4, whose interface package p has the actual g4, p.t is the
-- generic type of g4, which denotes INTEGER (LRM 6.5.3, 6.5.5), so at0
-- returns INTEGER. NVC 1.23.1 accepts it; GHDL 6.1.0 crashes.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 502..515 (others => 0) : work.g4.vec
-- CHECK-NEXT: 513..514 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 543..561 work.u4.at0(v) + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 543..557 work.u4.at0(v) : std.standard.integer via work.u4.at0
-- CHECK-NEXT: 555..556 v : work.g4.vec
-- CHECK-NEXT: 560..561 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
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
  constant c : integer := work.u4.at0(v) + 1;
end package;
