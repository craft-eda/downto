-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.scale : [std.standard.real, std.standard.real return std.standard.real]
-- CHECK-NEXT: parameter work.p.scale.x : std.standard.real
-- CHECK-NEXT: parameter work.p.scale.k : std.standard.real
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function scale(x : real; k : real := 2.0) return real;
end;
