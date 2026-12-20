entity cpu is end entity CPU;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..29 Entity cpu
