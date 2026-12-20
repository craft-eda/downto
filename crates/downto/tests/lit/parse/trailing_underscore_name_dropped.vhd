entity trailing_ is end;
entity good is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 25..44 Entity good
-- CHECK: input.vhd:7..16: error[DT0003]
