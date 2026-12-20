-- The name of a design unit is not a declaration of the unit's own
-- declarative region, so a declaration of that region hides it, whether
-- overloadable or not (LRM 12.3): an enumeration literal named like the
-- entity, and a function named like the architecture or the package.
-- NVC 1.23.1 and GHDL 6.1.0 both analyse this design.
-- RUN: downto bind --candidates p.vhd | FileCheck %s
-- CHECK: work.e entity p.vhd
-- CHECK: 241..242 e -> work.e.e@literal
-- CHECK: work.e(a) architecture p.vhd
-- CHECK: 374..375 a -> work.e(a).a@function
-- CHECK: 410..411 p -> work.p.p@function
-- CHECK-NOT: unresolved
-- FILE: p.vhd
package p is
  function p return integer;
  constant k : integer := 0;
end package;
package body p is
  function p return integer is
  begin
    return 2;
  end function;
end package body;
entity e is
  type t is (e, f);
  constant d : t := e;
end entity;
architecture a of e is
  function a return integer is
  begin
    return 1;
  end function;
  constant c : integer := a;
  constant g : integer := work.p.p;
begin
end architecture;
