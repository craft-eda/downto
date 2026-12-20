-- Physical literals keep value and unit; a unit name alone is a name.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype time) := (phys 10 ns)
-- CHECK-NEXT: 1 constant b : (subtype time) := (phys 1.5 ns)
-- CHECK-NEXT: 2 constant c : (subtype time) := ns
-- CHECK-NEXT: 3 constant d : (subtype time) := (phys 10 ps)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : time := 10 ns;
  constant b : time := 1.5 ns;
  constant c : time := ns;
  constant d : time := 16#A# ps;
end package;
