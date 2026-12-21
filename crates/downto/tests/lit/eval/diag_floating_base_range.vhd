-- The base range of a floating type is left to the implementation (LRM
-- 5.2.5.1); downto takes the whole binary64 range, so celsius'base'low is the
-- most negative binary64 value and cold lies outside celsius (DT0400).
-- NVC 1.23.1 and GHDL 6.1.0 take the declared range and accept this.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).cold : error
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   type work.q.celsius = range -273.15 to 1000.0
-- CHECK-NEXT: t.vhd:158..182: error[DT0400]: value -1.7976931348623157e308 is outside the range -273.15 to 1000.0 of celsius
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package q is type celsius is range -273.15 to 1_000.0; end package;
use work.q.all; entity e is end entity;
architecture a of e is constant COLD : celsius := celsius'base'low + 300.0; begin end architecture;
