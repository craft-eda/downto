-- A deviation of the strict mode table is a warning by default and an
-- error under --strict, as in batch eval: a default of a parameter that is
-- not static (DT0902).
-- RUN: downto serve session --strict | FileCheck %s
-- CHECK: publish t.vhd v1
-- CHECK-NEXT: 1:27-1:30 error DT0902
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open t.vhd
-- FILE: t.vhd
package p is
  procedure q (t : time := now);
end package;
