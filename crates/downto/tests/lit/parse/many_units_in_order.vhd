entity a is end; entity b is end; entity c is end;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..16 Entity a
-- CHECK-NEXT: 17..33 Entity b
-- CHECK-NEXT: 34..50 Entity c
