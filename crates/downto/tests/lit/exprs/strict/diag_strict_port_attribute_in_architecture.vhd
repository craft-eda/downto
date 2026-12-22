-- Under --strict, an attribute specification for a port or a generic of
-- an entity in the declarative part of an architecture is DT0904: the
-- specification belongs in the entity (LRM 7.1, 7.2). The use of the
-- attribute still resolves, and nothing else changes.
-- RUN: not downto exprs --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 38..39 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 150..154 "A1" : std.standard.string
-- CHECK-NEXT: 191..195 "G1" : std.standard.string
-- CHECK-NEXT: 222..227 d'pin : std.standard.string attribute pin
-- CHECK-NEXT: t.vhd:129..132: error[DT0904]: attribute pin of port d is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)
-- CHECK-NEXT: t.vhd:168..171: error[DT0904]: attribute pin of generic g is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : integer := 1);
  port (d : in bit);
end;
architecture a of e is
  attribute pin : string;
  attribute pin of d : signal is "A1";
  attribute pin of g : constant is "G1";
  constant c : string := d'pin;
begin
end;
