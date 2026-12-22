-- Under --strict, an attribute specification for a port in the entity
-- that declares it, and one for a signal of the architecture in the
-- architecture, are where LRM 7.2 places them: no DT0904.
-- RUN: downto exprs --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 38..39 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 122..126 "A1" : std.standard.string
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 207..211 "T1" : std.standard.string
-- CHECK-NEXT: 238..243 d'pin : std.standard.string attribute pin
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : integer := 1);
  port (d : in bit);
  attribute pin : string;
  attribute pin of d : signal is "A1";
end;
architecture a of e is
  signal t : bit;
  attribute pin of t : signal is "T1";
  constant c : string := d'pin;
begin
end;
