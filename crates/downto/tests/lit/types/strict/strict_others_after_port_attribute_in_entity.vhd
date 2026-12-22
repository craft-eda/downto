-- In the entity, others after a specification for a port covers only
-- the ports not named before it, which is legal (LRM 7.2).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK:   attribute work.e.pin : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit; q : in bit);
  attribute pin : string;
  attribute pin of d : signal is "A1";
  attribute pin of others : signal is "OTHERS";
end;
