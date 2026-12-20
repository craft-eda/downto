-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.short_time : std.standard.time range 0 ns to 1 us
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype short_time is time range 0 ns to 1 us;
end;
