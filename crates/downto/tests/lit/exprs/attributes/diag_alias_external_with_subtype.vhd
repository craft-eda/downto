-- An alias of an external name takes no subtype indication (LRM 6.6.2);
-- both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 100..121 <<signal .e.s : bit>> : std.standard.bit
-- CHECK-NEXT: t.vhd:89..90: error[DT0333]: an alias of an external name takes no subtype indication
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s : bit;
begin
  b : block is
    alias x : bit is <<signal .e.s : bit>>;
  begin
  end block;
end;
