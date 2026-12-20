architecture rtl of cpu is begin end;
architecture RTL2 of Work.Cpu is begin end architecture rtl2;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..37 Architecture rtl of cpu
-- CHECK-NEXT: 38..99 Architecture RTL2 of Work.Cpu
