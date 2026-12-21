-- A generic subprogram declared in a generic package and instantiated
-- through an instance of that package has the package's generic types
-- replaced too (LRM 4.4, 4.9, 6.5.3): conv has the profile [boolean
-- return integer], which to_i conforms to (LRM 4.10). NVC 1.23.1 accepts
-- it; GHDL 6.1.0 crashes.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 563..574 s(true) + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 563..570 s(true) : std.standard.integer via work.u.s
-- CHECK-NEXT: 565..569 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 573..574 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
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
  function s is new work.i1.mk generic map (u => boolean, conv => to_i);
  constant c : integer := s(true) + 1;
end package;
