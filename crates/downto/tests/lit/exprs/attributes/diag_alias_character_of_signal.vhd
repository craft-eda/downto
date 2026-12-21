-- A character literal alias designator must denote an enumeration literal
-- (LRM 6.6.1). Both reference tools accept this.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 73..74 s : std.standard.bit
-- CHECK-NEXT: t.vhd:66..69: error[DT0333]: alias '0' must denote an enumeration literal, not a signal
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s : bit;
  alias '0' is s;
begin
end;
