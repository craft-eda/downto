-- The entity's specification for all signals covers its port, whatever
-- the order of the design units in the file, so a specification for the
-- port in the architecture is a second value: DT0331 (LRM 7.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:35..38: error[DT0331]: port z already has a value of attribute pin from a specification in the entity (LRM 7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
architecture a of e is
  attribute pin of z : signal is "Z1";
begin
end;
entity e is
  port (z : in bit);
  attribute pin : string;
  attribute pin of all : signal is "Z0";
end;
