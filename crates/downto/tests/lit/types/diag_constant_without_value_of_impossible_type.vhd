-- A constant without a value outside a package declaration is one defect
-- when no constant can have its type: the type is reported and not the value.
-- RUN: not downto types a.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: DT0223
-- CHECK: a.vhd:86..88: error[DT0311]: a constant cannot be of file type ft
-- CHECK-NOT: DT0223
-- CHECK: a.vhd:105..107: error[DT0311]: a constant cannot be of access type at
-- CHECK-NOT: DT0223
-- CHECK: a.vhd:120..121: error[DT0223]: constant d has no value
-- FILE: a.vhd
entity e is
  type ft is file of integer;
  type at is access integer;
  constant b : ft;
  constant c : at;
  constant d : integer;
end entity;
