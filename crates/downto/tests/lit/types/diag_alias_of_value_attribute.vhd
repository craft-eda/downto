-- An alias denotes an object or a nonobject; the value of an attribute
-- such as 'EVENT is neither (LRM 6.6.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).clk : std.standard.bit
-- CHECK-NEXT: alias work.e(a).edge : untyped (alias-target)
-- CHECK-NEXT: t.vhd:76..85: error[DT0313]: an alias cannot denote the value of attribute 'event
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal clk : bit;
  alias edge is clk'event;
begin
end;
