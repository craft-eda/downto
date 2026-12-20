package p is end package; package body p is end;
entity e is end;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..25 Package p
-- CHECK-NEXT: 26..48 PackageBody p
-- CHECK-NEXT: 49..65 Entity e
