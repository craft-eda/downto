-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: procedure work.p.wait_rise : [std.standard.bit]
-- CHECK-NEXT: parameter work.p.wait_rise.s : std.standard.bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure wait_rise(signal s : in bit);
end;
