-- Before the end of its full declaration an incomplete type may only be the
-- designated type of an access type (LRM 5.4.2), also inside a subprogram
-- body nested in the declarative part before the full declaration. After
-- the full declaration, in the body of h, it is complete.
-- NVC 1.23.1 and GHDL 6.1.0 both reject the variable of g, at line 7.
-- RUN: not downto types e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:140..141: error[DT0306]: type t is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type t;
  function f return integer is
    function g return integer is
      variable v : t;
    begin
      return 0;
    end function;
  begin
    return 0;
  end function;
  type t is record
    x : integer;
  end record;
  function h return integer is
    variable v : t;
  begin
    return 0;
  end function;
begin
end architecture;
