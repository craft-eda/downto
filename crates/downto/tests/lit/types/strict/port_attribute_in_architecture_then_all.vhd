-- In an architecture, others and all cover only the named entities that
-- its own declarative part declares (LRM 7.2), not a port of the entity,
-- so they may follow a specification there for a port: no diagnostic.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK:   signal work.e(b).loc : std.standard.bit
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
