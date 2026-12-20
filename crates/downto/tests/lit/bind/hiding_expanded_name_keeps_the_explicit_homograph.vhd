-- An expanded name selects every declaration of its suffix in the package
-- (LRM 8.3), after hiding: the explicit MINIMUM of t hides the predefined
-- one of the package's region (LRM 12.3), so the name denotes one function.
-- NVC 1.23.1 and GHDL 6.1.0 both analyse this design.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: 287..288 p -> work.p@package
-- CHECK-NEXT: 289..296 minimum -> work.p.minimum@function
-- FILE: e.vhd
package p is
  type t is range 0 to 9;
  function minimum (a, b : t) return t;
end package;
package body p is
  function minimum (a, b : t) return t is
  begin
    return a;
  end function;
end package body;
entity e is
end entity;
architecture a of e is
  constant c : work.p.t := work.p.minimum(1, 2);
begin
end architecture;
