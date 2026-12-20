architecture rtl of cpu is begin end architecture other;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:50..55: error[DT0102]: closing name differs from opening name
