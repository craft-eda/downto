-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: Entity cpu
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0101]: expected ';'
entity cpu is end
