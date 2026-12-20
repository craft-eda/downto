-- Matching relational operators of VHDL-2008.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype std_ulogic) := (?= x y)
-- CHECK-NEXT: 1 constant b : (subtype std_ulogic) := (?/= x y)
-- CHECK-NEXT: 2 constant c : (subtype std_ulogic) := (?< x y)
-- CHECK-NEXT: 3 constant d : (subtype std_ulogic) := (?>= x y)
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : std_ulogic := x ?= y;
  constant b : std_ulogic := x ?/= y;
  constant c : std_ulogic := x ?< y;
  constant d : std_ulogic := x ?>= y;
end package;
