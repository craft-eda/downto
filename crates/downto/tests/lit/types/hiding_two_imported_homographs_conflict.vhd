-- Two explicit homographs from different packages are both potentially
-- visible; neither becomes directly visible (LRM 12.4), so the call is
-- ambiguous to the reference tools.
-- RUN: downto types --unit work.r --overloads f t.vhd | FileCheck %s
-- CHECK: work.r package t.vhd
-- CHECK-NEXT: constant work.r.c : std.standard.integer
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: conflict work.p.f [std.standard.integer return std.standard.integer] with work.q.f
-- CHECK-NEXT: conflict work.q.f [std.standard.integer return std.standard.integer] with work.p.f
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
