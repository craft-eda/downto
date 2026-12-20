entity a is end entity;
entity b is end entity b;
entity c is end c;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..23 Entity a
-- CHECK-NEXT: 24..49 Entity b
-- CHECK-NEXT: 50..68 Entity c
