-- Potentially visible declarations with the same designator are all made
-- directly visible when each is a subprogram or an enumeration literal
-- (LRM 12.4 c), even when they are homographs: overload resolution at the
-- call decides, here by the formal name.
-- RUN: downto types --unit work.r --overloads f t.vhd | FileCheck %s
-- CHECK: work.r package t.vhd
-- CHECK-NEXT: constant work.r.c : std.standard.integer
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.p.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: visible work.q.f [std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
end;
package body p is
  function f(x : integer) return integer is begin return x; end function;
end;
package q is
  function f(y : integer) return integer;
end;
package body q is
  function f(y : integer) return integer is begin return y; end function;
end;
use work.p.all, work.q.all;
package r is
  constant c : integer := f(x => 1);
end;
