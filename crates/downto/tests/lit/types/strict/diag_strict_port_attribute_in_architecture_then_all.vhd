-- Under --strict, only the specifications for the ports are reported
-- (DT0904); the following others and all are legal (LRM 7.2).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK:   signal work.e(b).loc : std.standard.bit
-- CHECK-NEXT: t.vhd:111..114: error[DT0904]: attribute pin of port d is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)
-- CHECK-NEXT: t.vhd:246..249: error[DT0904]: attribute pin of port q is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit; q : in bit);
  attribute pin : string;
end;
architecture a of e is
  attribute pin of d : signal is "A1";
  signal loc : bit;
  attribute pin of all : signal is "ALL";
begin
end;
architecture b of e is
  attribute pin of q : signal is "B1";
  signal loc : bit;
  attribute pin of others : signal is "OTHERS";
begin
end;
