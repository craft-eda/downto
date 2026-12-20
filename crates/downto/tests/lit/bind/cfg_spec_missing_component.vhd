-- The component name of a configuration specification must denote a visible
-- component declaration (LRM 7.3.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 95..99 nope -> unresolved
-- CHECK-NEXT: 122..126 comp -> work.top(rtl).comp@component
-- CHECK-NOT: error
-- CHECK: e.vhd:95..99: error[DT0217]: no component nope is visible
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
  end component;
  for all : nope use open;
begin
  u : comp;
end;
