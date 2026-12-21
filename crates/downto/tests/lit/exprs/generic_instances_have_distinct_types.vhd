-- Each package instance declares its own types (LRM 4.9): r1 and s1 share
-- p1.ring_t. A member type through an instance is the uninstantiated
-- declaration with the generic type replaced by its actual (LRM 6.5.3), so
-- first returns integer through both instances. Both reference tools
-- accept it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 407..408 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 490..491 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 523..536 (others => 0) : work.u.p1.ring_t
-- CHECK-NEXT: 534..535 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 567..569 r1 : work.u.p1.ring_t
-- CHECK-NEXT: 600..613 (others => 1) : work.u.p2.ring_t
-- CHECK-NEXT: 611..612 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 641..668 p1.first(r1) + p2.first(r2) : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 641..653 p1.first(r1) : std.standard.integer via work.u.p1.first
-- CHECK-NEXT: 650..652 r1 : work.u.p1.ring_t
-- CHECK-NEXT: 656..668 p2.first(r2) : std.standard.integer via work.u.p2.first
-- CHECK-NEXT: 665..667 r2 : work.u.p2.ring_t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package ring_gpkg is
  generic (type element_t; DEPTH : positive);
  type ring_t is array (0 to DEPTH - 1) of element_t;
  function first(r : ring_t) return element_t;
end package;
package body ring_gpkg is
  function first(r : ring_t) return element_t is
  begin
    return r(0);
  end function;
end package body;
package u is
  package p1 is new work.ring_gpkg generic map (element_t => integer, DEPTH => 4);
  package p2 is new work.ring_gpkg generic map (element_t => integer, DEPTH => 4);
  constant r1 : p1.ring_t := (others => 0);
  constant s1 : p1.ring_t := r1;
  constant r2 : p2.ring_t := (others => 1);
  constant i : integer := p1.first(r1) + p2.first(r2);
end package;
