-- Parentheses are kept as their own expression.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (* (paren (+ 1 2)) 3)
-- CHECK-NEXT: 1 constant b : (subtype integer) := (paren (paren x))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := (1 + 2) * 3;
  constant b : integer := ((x));
end package;
