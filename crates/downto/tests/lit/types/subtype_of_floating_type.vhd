-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.unit_interval : std.standard.real range 0.0 to 1.0
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype unit_interval is real range 0.0 to 1.0;
end;
