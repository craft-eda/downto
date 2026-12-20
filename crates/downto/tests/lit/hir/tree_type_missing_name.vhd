-- A type declaration without a name still lowers its definition.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type <missing> range (to (- 1.0) 1.0)
-- CHECK-NEXT: 1 implicit <missing>
-- CHECK-NEXT: 2 type <missing> record
-- CHECK-NEXT: 0 field a : (subtype boolean)
-- CHECK-NEXT: 3 implicit <missing>
-- CHECK-NEXT: 4 type <missing> array (natural range <>) of (subtype bit)
-- CHECK-NEXT: 5 implicit <missing>
-- CHECK-NEXT: 6 type <missing> file of integer
-- CHECK-NEXT: 7 implicit <missing>
-- CHECK-NEXT: p.vhd:19..19: error[DT0101]: expected an identifier
-- CHECK-NEXT: p.vhd:49..49: error[DT0101]: expected an identifier
-- CHECK-NEXT: p.vhd:92..92: error[DT0101]: expected an identifier
-- CHECK-NEXT: p.vhd:136..136: error[DT0101]: expected an identifier
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type  is range -1.0 to 1.0;
  type  is record a : boolean; end record;
  type  is array (natural range <>) of bit;
  type  is file of integer;
end package;
