entity signal is end;
package Units is end package;
entity view is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: signal
-- CHECK-NOT: Units
-- CHECK: Entity view
-- CHECK: input.vhd:7..7: error[DT0101]: expected a basic identifier
-- CHECK-NOT: error
