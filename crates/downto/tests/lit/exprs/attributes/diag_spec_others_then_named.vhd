-- A specification for others is the last one for its class (LRM 7.2).
-- GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 128..133 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT: 169..173 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: t.vhd:147..151: error[DT0331]: attribute keep of class signal follows a specification for others of that class, which must be the last one
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute keep : boolean;
  signal s, t : bit;
  attribute keep of others : signal is false;
  attribute keep of t : signal is true;
begin
end;
