-- Declarations with different parameter and result type profiles are not
-- homographs, so both stay visible (LRM 4.5.3, 12.3).
-- RUN: downto types --overloads f t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f[1] : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.f[1].x : std.standard.integer
-- CHECK-NEXT: function work.p.f[2] : [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: parameter work.p.f[2].x : std.standard.bit
-- CHECK-NEXT: function work.p.f[3] : [std.standard.integer return std.standard.bit]
-- CHECK-NEXT: parameter work.p.f[3].x : std.standard.integer
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.p.f[1] [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: visible work.p.f[2] [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: visible work.p.f[3] [std.standard.integer return std.standard.bit]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  function f(x : bit) return integer;
  function f(x : integer) return bit;
end;
