-- Two instances of one generic package with equal actuals still declare
-- distinct types (LRM 4.9, 5.1), so a p2.ring_t value is no p1.ring_t.
-- NVC and GHDL both reject the assignment.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK: 567..580 (others => 1) : work.u.p2.ring_t
-- CHECK: 611..613 r2 : error
-- CHECK: t.vhd:611..613: error[DT0302]: expression of type p2.ring_t where type p1.ring_t is required
-- CHECK-NOT: error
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
  constant r2 : p2.ring_t := (others => 1);
  constant s2 : p1.ring_t := r2;
  constant i : integer := p1.first(r1) + p2.first(r2);
end package;
