-- A declaration in the unit hides a homograph made visible by a use clause
-- (LRM 12.4), so the call in the body of q is not ambiguous.
-- RUN: downto types --unit work.q --overloads f t.vhd | FileCheck %s
-- CHECK: work.q package t.vhd
-- CHECK-NEXT: function work.q.f : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.q.f.x : std.standard.integer
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: hidden work.p.f [std.standard.integer return std.standard.integer] by work.q.f
-- CHECK-NEXT: visible work.q.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: work.q package body t.vhd
-- CHECK-NEXT: function work.q(body).f : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.q(body).f.x : std.standard.integer
-- CHECK-NEXT: constant work.q(body).c : std.standard.integer
-- CHECK-NEXT: overloads f in work.q(body).f
-- CHECK-NEXT: hidden work.p.f [std.standard.integer return std.standard.integer] by work.q.f
-- CHECK-NEXT: visible work.q.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: hidden work.p.f [std.standard.integer return std.standard.integer] by work.q.f
-- CHECK-NEXT: visible work.q.f [std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
end;
use work.p.all;
package q is
  function f(x : integer) return integer;
end;
package body q is
  function f(x : integer) return integer is begin return x; end function;
  constant c : integer := f(1);
end;
