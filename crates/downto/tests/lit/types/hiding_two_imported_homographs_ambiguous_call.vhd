-- With both homographs visible, a call that neither the formal name nor
-- the types tell apart is ambiguous; the reference tools reject it at the
-- call, which is expression typing, so the dump still lists both.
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
package q is
  function f(x : integer) return integer;
end;
use work.p.all, work.q.all;
package r is
  constant c : integer := f(1);
end;
