-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: Entity
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0101]: expected 'end' in design unit
entity e is
