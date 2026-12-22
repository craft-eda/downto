-- A port that the entity already gives a value of an attribute gets no
-- second value from a specification in the architecture: a named entity
-- has at most one value of an attribute (LRM 7.2). This is DT0331 in both
-- modes, whatever the placement of the second specification.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:138..141: error[DT0331]: port z already has a value of attribute pin from a specification in the entity (LRM 7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (z : in bit);
  attribute pin : string;
  attribute pin of z : signal is "Z0";
end;
architecture a of e is
  attribute pin of z : signal is "Z1";
begin
end;
