-- An instantiated unit introduced by the reserved word component must name a
-- visible component declaration (LRM 11.7.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 68..72 nope -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:68..72: error[DT0217]: no component nope is visible
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
begin
  u : component nope;
end;
