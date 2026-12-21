-- An entity has one value of an attribute (LRM 7.2); both reference
-- tools reject a second one.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 120..124 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 160..165 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT: t.vhd:138..142: error[DT0331]: signal s already has a value of attribute keep
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute keep : boolean;
  signal s : bit;
  attribute keep of s : signal is true;
  attribute keep of s : signal is false;
begin
end;
