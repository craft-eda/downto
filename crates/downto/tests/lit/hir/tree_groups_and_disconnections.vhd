-- Group templates, groups and disconnection specifications.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 group template pair
-- CHECK-NEXT: 1 group template many
-- CHECK-NEXT: 2 signal a : (subtype resolved_bit) bus
-- CHECK-NEXT: 3 signal b : (subtype resolved_bit) bus
-- CHECK-NEXT: 4 group ab : pair (a, b)
-- CHECK-NEXT: 5 disconnect a : resolved_bit after (phys 1 ns)
-- CHECK-NEXT: 6 disconnect others : resolved_bit after (phys 2 ns)
-- CHECK-NEXT: 7 disconnect all : resolved_bit after (phys 3 ns)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  group pair is (signal, signal);
  group many is (constant <>);
  signal a, b : resolved_bit bus;
  group ab : pair (a, b);
  disconnect a : resolved_bit after 1 ns;
  disconnect others : resolved_bit after 2 ns;
  disconnect all : resolved_bit after 3 ns;
end package;
