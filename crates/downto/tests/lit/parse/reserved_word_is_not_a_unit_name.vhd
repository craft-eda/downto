entity signal is end;
package Units is end package;
entity view is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: signal
-- CHECK-NOT: Units
-- CHECK: Entity view
-- CHECK: input.vhd:7..13: error[DT0101]: a reserved word cannot be an identifier
-- CHECK-NEXT: input.vhd:30..35: error[DT0101]: a reserved word cannot be an identifier
-- CHECK-NOT: error
