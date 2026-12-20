package p is end;
package body p is end package body p;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 0..17 Package p
-- CHECK-NEXT: 18..55 PackageBody p
