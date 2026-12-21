-- A specification through an alias gives the aliased object its value
-- (LRM 7.2), so a second one for the object is a duplicate. GHDL rejects
-- it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 99..100 s : std.standard.bit
-- CHECK-NEXT: 136..137 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 172..173 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:151..154: error[DT0331]: signal s already has a value of attribute pin
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute pin : integer;
  signal s : bit;
  alias s2 is s;
  attribute pin of s2 : signal is 1;
  attribute pin of s : signal is 2;
begin
end;
