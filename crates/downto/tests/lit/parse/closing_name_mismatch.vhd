entity cpu is end entity alu;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:25..28: error[DT0102]: closing name differs from opening name
-- CHECK-NOT: Entity
