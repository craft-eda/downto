-- With both homographs visible, a call that neither the formal name nor
-- the types tell apart is ambiguous; the reference tools reject it at the
-- call, where expression typing reports it; the dump lists both.
-- RUN: not downto types --unit work.r --overloads f t.vhd 2>&1 | FileCheck %s
-- CHECK: work.r package t.vhd
-- CHECK-NEXT: constant work.r.c : std.standard.integer
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.p.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: visible work.q.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: t.vhd:187..191: error[DT0305]: ambiguous function f: 2 interpretations fit: work.p.f [integer return integer]; work.q.f [integer return integer]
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
