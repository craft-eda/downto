-- No entity of a class is declared after a specification for all or
-- others of that class (LRM 7.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 122..127 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT: t.vhd:138..139: error[DT0331]: signal t is declared after an attribute specification for all or others of class signal
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute keep : boolean;
  signal s : bit;
  attribute keep of all : signal is false;
  signal t : bit;
begin
end;
