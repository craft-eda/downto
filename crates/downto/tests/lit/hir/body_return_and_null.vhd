-- Return statements with and without a value.
-- RUN: downto hir --bodies --unit work.p p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 function f return integer
-- CHECK-NEXT: 1 procedure q
-- CHECK-NEXT: work.p package body p.vhd
-- CHECK-NEXT: 0 function f body return integer
-- CHECK-NEXT: 1 procedure q body
-- CHECK-NEXT: body function f
-- CHECK-NEXT: return (+ 1 2)
-- CHECK-NEXT: body procedure q
-- CHECK-NEXT: return
-- CHECK-NEXT: null
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  function f return integer;
  procedure q;
end package;
package body p is
  function f return integer is
  begin
    return 1 + 2;
  end function;
  procedure q is
  begin
    return;
    null;
  end procedure;
end package body;
