-- Index, open, element and record constraints.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 subtype a is (subtype bit_vector (index (downto 7 0)))
-- CHECK-NEXT: 1 subtype b is (subtype matrix (index (to 0 1)) (index (to 0 3)))
-- CHECK-NEXT: 2 subtype c is (subtype matrix (index open) (index (downto 7 0)))
-- CHECK-NEXT: 3 subtype d is (subtype rec (record (x (index (to 0 3))) (y (index (to 1 2)))))
-- CHECK-NEXT: 4 subtype e is (subtype real (range (to 0.0 1.0)))
-- CHECK-NEXT: 5 subtype f is (subtype t (index s'range))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  subtype a is bit_vector(7 downto 0);
  subtype b is matrix(0 to 1)(0 to 3);
  subtype c is matrix(open)(7 downto 0);
  subtype d is rec(x(0 to 3), y(1 to 2));
  subtype e is real range 0.0 to 1.0;
  subtype f is t(s'range);
end package;
