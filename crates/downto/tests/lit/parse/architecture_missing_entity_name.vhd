architecture rtl of is begin end;
entity ok is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: Architecture
-- CHECK: 34..51 Entity ok
-- CHECK: input.vhd:19..19: error[DT0101]: expected an identifier
