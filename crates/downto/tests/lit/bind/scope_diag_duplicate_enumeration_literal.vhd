-- The literals of one enumeration type are distinct, identifiers and character
-- literals alike (LRM 5.2.2.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:32..33: error[DT0208]: a is already declared in this declarative region
-- CHECK-NEXT: t.vhd:26..27: note: first declared here
-- CHECK-NEXT: t.vhd:43..46: error[DT0208]: 'x' is already declared in this declarative region
-- CHECK-NEXT: t.vhd:35..38: note: first declared here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is (a, b, A, 'x', c, 'x');
end package;
