-- A resolution function may be an operator symbol (LRM 6.3, 8.1); one that names no operator is DT0110.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 subtype wired_and is (subtype (resolved "and") bit)
-- CHECK-NEXT: 1 subtype wired_or is (subtype (resolved "or") bit_vector)
-- CHECK-NEXT: 2 subtype bad is (subtype (resolved "foo") bit)
-- CHECK-NEXT: p.vhd:103..108: error[DT0110]: operator symbol "foo" does not name an operator
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  subtype wired_and is "and" bit;
  subtype wired_or is "OR" bit_vector;
  subtype bad is "foo" bit;
end package;
