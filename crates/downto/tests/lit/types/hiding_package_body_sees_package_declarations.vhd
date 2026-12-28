-- RUN: downto types --overloads f t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.f.x : std.standard.integer
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.p.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: function work.p(body).f[1] : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p(body).f[1].x : std.standard.integer
-- CHECK-NEXT: function work.p(body).f[2] : [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: parameter work.p(body).f[2].x : std.standard.bit
-- CHECK-NEXT: overloads f in work.p(body).f[1]
-- CHECK-NEXT: visible work.p.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads f in work.p(body).f[2]
-- CHECK-NEXT: visible work.p(body).f[2] [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: visible work.p.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.p(body).f[2] [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: visible work.p.f [std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
end;
package body p is
  function f(x : integer) return integer is begin return x; end function;
  function f(x : bit) return integer is begin return 0; end function;
end;
