-- In the entity, all covers its ports, so all after a specification for
-- a port of the same class is DT0331 in both modes (LRM 7.2).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK:   attribute work.e.pin : std.standard.string
-- CHECK-NEXT: t.vhd:122..125: error[DT0331]: attribute pin is specified for all named entities of class signal after a specification that names one of them
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit; q : in bit);
  attribute pin : string;
  attribute pin of d : signal is "A1";
  attribute pin of all : signal is "ALL";
end;
