-- A specification for all of a class also decorates an entity named by an
-- earlier specification, which then has two values of the attribute
-- (LRM 7.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 120..124 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 162..167 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT: t.vhd:138..142: error[DT0331]: attribute keep is specified for all named entities of class signal after a specification that names one of them
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute keep : boolean;
  signal s : bit;
  attribute keep of s : signal is true;
  attribute keep of all : signal is false;
begin
end;
