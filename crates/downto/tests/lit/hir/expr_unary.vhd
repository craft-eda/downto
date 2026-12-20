-- Sign, abs, not, the condition operator and reduction operators are unary.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (- x)
-- CHECK-NEXT: 1 constant b : (subtype integer) := (+ x)
-- CHECK-NEXT: 2 constant c : (subtype integer) := (abs x)
-- CHECK-NEXT: 3 constant d : (subtype boolean) := (not y)
-- CHECK-NEXT: 4 constant e : (subtype boolean) := (?? s)
-- CHECK-NEXT: 5 constant f : (subtype bit) := (and v)
-- CHECK-NEXT: 6 constant g : (subtype bit) := (xnor v)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := -x;
  constant b : integer := +x;
  constant c : integer := abs x;
  constant d : boolean := not y;
  constant e : boolean := ?? s;
  constant f : bit := and v;
  constant g : bit := xnor v;
end package;
