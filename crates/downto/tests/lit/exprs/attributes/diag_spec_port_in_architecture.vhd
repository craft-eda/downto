-- An attribute of a port is specified in the entity that declares it
-- (LRM 7.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 120..124 "A1" : std.standard.string
-- CHECK-NEXT: t.vhd:99..102: error[DT0331]: attribute pin of port d must be specified in the declarative part that declares it
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit);
end;
architecture a of e is
  attribute pin : string;
  attribute pin of d : signal is "A1";
begin
end;
