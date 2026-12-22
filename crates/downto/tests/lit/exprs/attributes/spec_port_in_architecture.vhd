-- An attribute specification for a port or a generic of an entity stands
-- in the declarative part of the entity (LRM 7.2); one in the declarative
-- part of an architecture is a deviation, DT0904, accepted silently by
-- default: it decorates the interface object for uses within that
-- architecture.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 38..39 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 150..154 "A1" : std.standard.string
-- CHECK-NEXT: 191..195 "G1" : std.standard.string
-- CHECK-NEXT: 222..227 d'pin : std.standard.string attribute pin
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
