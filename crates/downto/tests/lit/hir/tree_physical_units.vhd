-- Physical units: the primary unit and secondary units with their values.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type distance physical (to 0 1000000000)
-- CHECK-NEXT: 1 unit nm primary
-- CHECK-NEXT: 2 unit um = (phys 1000 nm)
-- CHECK-NEXT: 3 unit mm = (phys 1000 um)
-- CHECK-NEXT: 4 implicit distance
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type distance is range 0 to 1E9
    units
      nm;
      um = 1000 nm;
      mm = 1000 um;
    end units distance;
end package;
