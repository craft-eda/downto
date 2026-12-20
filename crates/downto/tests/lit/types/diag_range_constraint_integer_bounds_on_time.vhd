-- Universal integer bounds convert to integer types only, so a range
-- constraint on TIME needs physical literals.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.short : std.standard.time range 0 to 10
-- CHECK-NEXT: t.vhd:43..50: error[DT0309]: the range constraint is a range of universal_integer, but must be of time
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype short is time range 0 to 10;
end;
