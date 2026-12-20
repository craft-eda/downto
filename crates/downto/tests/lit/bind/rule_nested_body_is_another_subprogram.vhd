-- A subprogram body completes a specification of its own declarative region,
-- or of the package or protected type its region completes (LRM 4.2, 12.3).
-- The g declared in the body of outer is another subprogram with the same
-- parameter names and profile as the package's g: it does not complete it,
-- and as a homograph of an inner region it hides it at the call.
-- NVC 1.23.1 and GHDL 6.1.0 both analyse this design.
-- RUN: downto bind --candidates p.vhd | FileCheck %s
-- CHECK: work.p package body p.vhd
-- CHECK: 308..309 x -> work.p(body).outer.g.x@parameter
-- CHECK-NEXT: 352..353 g -> work.p(body).outer.g@function
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  function g (x : integer) return integer;
  function outer return integer;
end package;
package body p is
  function g (x : integer) return integer is
  begin
    return x;
  end function;
  function outer return integer is
    function g (x : integer) return integer is
    begin
      return x + 1;
    end function;
  begin
    return g(1);
  end function;
end package body;
