-- Constants take their bounds from their values, and interface objects
-- from their actuals, so neither needs a constraint.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: port work.e.d : std.standard.bit_vector
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: constant work.e(a).msg : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit_vector);
end;
architecture a of e is
  constant msg : string := "hello";
begin
end;
