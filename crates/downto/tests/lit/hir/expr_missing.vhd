-- Recovered syntax lowers to a missing expression next to the syntax error.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := <missing>
-- CHECK-NEXT: 1 constant b : (subtype integer) := (+ 1 <missing>)
-- CHECK-NEXT: 2 constant c : (subtype integer) := (apply f 1 <missing>)
-- CHECK-NEXT: 3 constant d : (subtype integer) := 2
-- CHECK-NEXT: p.vhd:38..38: error[DT0101]: expected an expression
-- CHECK-NEXT: p.vhd:70..70: error[DT0101]: expected an expression
-- CHECK-NEXT: p.vhd:103..103: error[DT0101]: expected an expression
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := ;
  constant b : integer := 1 + ;
  constant c : integer := f(1, );
  constant d : integer := 2;
end package;
