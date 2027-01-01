-- Within the specification of a subprogram every declaration with its
-- designator is hidden (LRM 12.3), so a type mark in the profile of a body
-- selects nothing from the subprogram that the body completes: not for a
-- parameter, a result, a selected prefix, a procedure or a subprogram that a
-- body declares. Inside the body the name selects again.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: p.vhd:159..162: error[DT0218]: bit is selected from function f, so the name denotes no type or subtype (LRM 8.3)
-- CHECK: p.vhd:250..253: error[DT0218]: bit is selected from function r, so the name denotes no type or subtype (LRM 8.3)
-- CHECK: p.vhd:316..319: error[DT0218]: bit is selected from function g, so the name denotes no type or subtype (LRM 8.3)
-- CHECK: p.vhd:440..443: error[DT0218]: bit is selected from procedure q, so the name denotes no type or subtype (LRM 8.3)
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  function f (a : bit) return bit;
  function r (a : bit) return bit;
  procedure q (a : bit);
end package;
package body p is
  function f (a : f.bit) return bit is
  begin
    return a;
  end function;
  function r (a : bit) return p.r.bit is
    function g (b : bit) return bit;
    function g (b : g.bit) return bit is
    begin
      return b;
    end function;
  begin
    return r.a;
  end function;
  procedure q (a : q.bit) is
  begin
  end procedure;
end package body;
