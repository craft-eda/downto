-- Subprogram locals belong to its body; nested subprogram bodies are nested bodies.
-- RUN: downto hir --bodies p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: work.p package body p.vhd
-- CHECK-NEXT: 0 function f body return integer
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype integer)
-- CHECK-NEXT: body function f
-- CHECK-NEXT: 0 constant k : (subtype integer) := 2
-- CHECK-NEXT: 1 variable acc : (subtype integer) := 0
-- CHECK-NEXT: 2 function g body return integer
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant y in : (subtype integer)
-- CHECK-NEXT: variable-assign acc := (apply g x)
-- CHECK-NEXT: return acc
-- CHECK-NEXT: body function g
-- CHECK-NEXT: 0 variable z : (subtype integer)
-- CHECK-NEXT: return (* y k)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
end package;
package body p is
  function f (x : integer) return integer is
    constant k : integer := 2;
    variable acc : integer := 0;
    function g (y : integer) return integer is
      variable z : integer;
    begin
      return y * k;
    end function;
  begin
    acc := g(x);
    return acc;
  end function;
end package body;
