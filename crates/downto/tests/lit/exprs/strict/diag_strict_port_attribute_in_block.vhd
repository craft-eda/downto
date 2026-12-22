-- An attribute specification for a port of the entity in the declarative
-- part of a block of the architecture is an error in both modes (LRM 7.2):
-- only the declarative part of the architecture itself is a deviation, so
-- --strict reports DT0206 and nothing in the reserved range.
-- RUN: not downto exprs --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 143..147 "B1" : std.standard.string
-- CHECK-NEXT: t.vhd:129..130: error[DT0206]: d is not declared in this declarative part
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit);
  attribute pin : string;
end;
architecture a of e is
begin
  b : block is
    attribute pin of d : signal is "B1";
  begin
  end block;
end;
