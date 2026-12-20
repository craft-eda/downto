package p is end package q;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:25..26: error[DT0102]
