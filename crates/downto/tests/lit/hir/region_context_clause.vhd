-- Library and use clauses of a unit's context are entries of its root region, in order.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 library ieee
-- CHECK-NEXT: 1 library other
-- CHECK-NEXT: 2 use ieee.std_logic_1164.all, other.p.c
-- CHECK-NEXT: 3 use work.q
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
library ieee, other;
use ieee.std_logic_1164.all, other.p.c;
use work.q;
package p is
end package;
