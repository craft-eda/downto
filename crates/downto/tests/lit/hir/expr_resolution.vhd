-- Resolution indications: a function name, an element resolution and a record resolution.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 subtype a is (subtype (resolved resolved) std_ulogic)
-- CHECK-NEXT: 1 subtype b is (subtype (resolved (element resolved)) std_ulogic_vector)
-- CHECK-NEXT: 2 subtype c is (subtype (resolved (element (element resolved))) matrix)
-- CHECK-NEXT: 3 subtype d is (subtype (resolved (record (x resolved) (y (element resolved)))) rec)
-- CHECK-NEXT: 4 subtype e is (subtype (resolved lib.pkg.f) t)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  subtype a is resolved std_ulogic;
  subtype b is (resolved) std_ulogic_vector;
  subtype c is ((resolved)) matrix;
  subtype d is (x resolved, y (resolved)) rec;
  subtype e is lib.pkg.f t;
end package;
