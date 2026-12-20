-- Each label in an instantiation list must be the label of a component
-- instantiation statement in the enclosing block (LRM 7.3.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 89..90 v -> unresolved
-- CHECK-NEXT: 93..97 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 120..124 comp -> work.top(rtl).comp@component
-- CHECK-NOT: error
-- CHECK: e.vhd:89..90: error[DT0206]: no component instantiation labelled v
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
  end component;
  for v : comp use open;
begin
  u : comp;
end;
