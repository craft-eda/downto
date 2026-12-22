-- Under --strict, two specifications of one attribute for a port in the
-- architecture are each DT0904, and the second is DT0331 as well (LRM 7.2).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:99..102: error[DT0904]: attribute pin of port z is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)
-- CHECK-NEXT: t.vhd:138..141: error[DT0331]: port z already has a value of attribute pin
-- CHECK-NEXT: t.vhd:138..141: error[DT0904]: attribute pin of port z is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (z : in bit);
  attribute pin : string;
end;
architecture a of e is
  attribute pin of z : signal is "Z1";
  attribute pin of z : signal is "Z2";
begin
end;
