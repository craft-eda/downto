-- Bounds that depend on a parameter are compared in each call that is executed
-- (LRM 6.6.2): f(7) is legal, f(5) is not.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:360..364: error[DT0419]: the subtype of this alias has the range 0 to 7, but its object has the range 0 to 5: the bounds and direction must be the same (LRM 6.6.2), in the call of f
-- CHECK-NEXT: t.vhd:182..202: note: evaluation stopped here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function f (n : natural) return natural;
end;
package body p is
  function f (n : natural) return natural is
    constant c : natural range 0 to n := n;
    alias a : natural range 0 to 7 is c;
  begin
    return a;
  end;
end;
use work.p.all;
entity e is end;
architecture x of e is
  constant ok : natural := f(7);
  constant bad : natural := f(5);
begin
end;
