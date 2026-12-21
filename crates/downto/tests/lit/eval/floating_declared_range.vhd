-- 'LOW of a floating type is the low bound of its declared range (LRM
-- 16.2.2), so cold is 26.85 within celsius. NVC 1.23.1 and GHDL 6.1.0
-- accept this with the same value.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).cold = 26.850000000000023
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   type work.q.celsius = range -273.15 to 1000.0
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package q is type celsius is range -273.15 to 1_000.0; end package;
use work.q.all; entity e is end entity;
architecture a of e is constant COLD : celsius := celsius'low + 300.0; begin end architecture;
