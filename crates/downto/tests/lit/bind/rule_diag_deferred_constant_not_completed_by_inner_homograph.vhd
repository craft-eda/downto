-- Only the package body holds the full declaration of a deferred constant
-- of its package: a constant of the same name declared in a subprogram, a
-- nested package body or a protected type body inside it is another
-- constant, and p.b there still names the deferred constant before its
-- full declaration (LRM 4.8, 12.3). After the full declaration b may be
-- named. NVC 1.23.1 and GHDL 6.1.0 both reject the design.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:314..315: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:442..443: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:602..603: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant b : integer;
  function f return integer;
  package n is
    function g return integer;
  end package n;
  type pt is protected
    function h return integer;
  end protected;
end package;
package body p is
  function f return integer is
    constant b : integer := 1;
  begin
    return p.b;
  end function;
  package body n is
    constant b : integer := 2;
    function g return integer is
    begin
      return p.b;
    end function;
  end package body n;
  type pt is protected body
    constant b : integer := 3;
    function h return integer is
    begin
      return p.b;
    end function;
  end protected body;
  constant b : integer := 4;
  function late return integer is
  begin
    return b;
  end function;
end package body;
