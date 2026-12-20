architecture rtl of is begin end;
entity ok is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 34..51 Entity ok
-- CHECK-NOT: Architecture
-- CHECK: input.vhd:20..20: error[DT0101]: expected a basic identifier
