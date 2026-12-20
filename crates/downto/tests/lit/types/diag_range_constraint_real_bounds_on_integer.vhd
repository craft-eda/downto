-- The bounds of a range constraint must be of the type of the subtype
-- they constrain (LRM 5.2.1); universal real bounds do not convert to an
-- integer type.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.code : std.standard.integer range 0.0 to 15.0
-- CHECK-NEXT: t.vhd:45..56: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype code is integer range 0.0 to 15.0;
end;
