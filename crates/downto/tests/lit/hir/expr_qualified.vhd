-- Qualified expressions keep the type mark and the operand.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := (qualified integer (paren 1))
-- CHECK-NEXT: 1 constant b : (subtype bit_vector) := (qualified bit_vector (aggregate (=> others '0')))
-- CHECK-NEXT: 2 constant c : (subtype t) := (qualified lib.pkg.t (aggregate (=> x 1)))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := integer'(1);
  constant b : bit_vector := bit_vector'(others => '0');
  constant c : t := lib.pkg.t'(x => 1);
end package;
