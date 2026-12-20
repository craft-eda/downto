-- A subprogram alias names a signature that selects one overload
-- (LRM 6.6.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f[1] : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.f[1].x : std.standard.integer
-- CHECK-NEXT: function work.p.f[2] : [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: parameter work.p.f[2].x : std.standard.bit
-- CHECK-NEXT: alias work.p.g : work.p.f[2] [std.standard.bit return std.standard.bit]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  function f(x : bit) return bit;
  alias g is f [bit return bit];
end;
