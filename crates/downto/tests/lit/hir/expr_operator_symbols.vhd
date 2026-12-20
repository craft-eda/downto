-- Operator symbols name operators, compared without case; others are DT0110.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (apply "+" 1 2)
-- CHECK-NEXT: 1 constant b : (subtype bit) := (apply "and" x y)
-- CHECK-NEXT: 2 constant c : (subtype integer) := (apply "foo" 1)
-- CHECK-NEXT: 3 constant d : (subtype integer) := (apply pkg."??" s)
-- CHECK-NEXT: 4 constant e : (subtype integer) := (apply pkg."mod " 1 2)
-- CHECK-NEXT: p.vhd:111..116: error[DT0110]: operator symbol "foo" does not name an operator
-- CHECK-NEXT: p.vhd:190..196: error[DT0110]: operator symbol "mod " does not name an operator
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := "+"(1, 2);
  constant b : bit := "AND"(x, y);
  constant c : integer := "foo"(1);
  constant d : integer := pkg."??"(s);
  constant e : integer := pkg."mod "(1, 2);
end package;
