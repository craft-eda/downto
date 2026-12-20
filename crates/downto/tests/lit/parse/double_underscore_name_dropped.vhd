entity bad__name is end;
entity good is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: bad__name
-- CHECK: 25..44 Entity good
-- CHECK: input.vhd:7..16: error[DT0003]: invalid underscore in basic identifier
-- CHECK: input.vhd:7..7: error[DT0101]: expected a basic identifier
