-- Enumeration literals are entries of the declaring region, identifiers and characters alike.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type state enumeration
-- CHECK-NEXT: 1 literal idle
-- CHECK-NEXT: 2 literal 'x'
-- CHECK-NEXT: 3 literal run
-- CHECK-NEXT: 4 literal 'X'
-- CHECK-NEXT: 5 implicit state
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type state is (Idle, 'x', Run, 'X');
end package;
