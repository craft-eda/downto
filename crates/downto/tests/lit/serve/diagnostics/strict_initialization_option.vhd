-- initializationOptions.strict chooses strict mode as --strict does.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish t.vhd v1
-- CHECK-NEXT: 1:27-1:30 error DT0902
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize {"initializationOptions":{"strict":true}}
open t.vhd
-- FILE: t.vhd
package p is
  procedure q (t : time := now);
end package;
