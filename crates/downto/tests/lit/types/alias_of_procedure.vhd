-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: procedure work.p.step : [std.standard.integer]
-- CHECK-NEXT: parameter work.p.step.n : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: alias work.p.advance : work.p.step [std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure step(n : natural);
  alias advance is step [natural];
end;
