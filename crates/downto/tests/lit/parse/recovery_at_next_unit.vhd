entity is end;
entity ok is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 15..32 Entity ok
-- CHECK: input.vhd:7..7: error[DT0101]: expected a basic identifier
