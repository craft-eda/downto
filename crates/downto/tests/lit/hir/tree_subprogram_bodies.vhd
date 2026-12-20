-- A subprogram body contributes its specification to the item tree; its locals belong to its body.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 function f return integer
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype integer)
-- CHECK-NEXT: work.p package body p.vhd
-- CHECK-NEXT: 0 function f body return integer
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype integer)
-- CHECK-NEXT: 1 procedure q body
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  function f (x : integer) return integer;
end package;
package body p is
  function f (x : integer) return integer is
    variable y : integer;
  begin
    return x;
  end function;
  procedure q is
  begin
  end procedure;
end package body;
